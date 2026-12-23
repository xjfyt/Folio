//! Convert local images to self-contained inline Word drawings.

use std::io::Read;
use std::path::{Path, PathBuf};

use crate::export::{MAX_EXPORT_ASSET_BYTES, resolve_local_asset};
use crate::image;
use plinth_backend::fs;
use sha2::{Digest, Sha256};

pub(super) struct Picture {
    pub bytes: Vec<u8>,
    // Logical dimensions at 96 dpi. The embedded PNG can have higher density.
    pub width: u32,
    pub height: u32,
}

// Unsaved documents have no directory against which to resolve links. Only an
// exact, content-addressed paste under the app-supplied cache is eligible.
fn draft_asset(src: &str, cache: &Path) -> Option<PathBuf> {
    let path = crate::links::local_target(None, src)?;
    let stem = path.file_stem()?.to_str()?;
    if cache.file_name()? != "draft-images"
        || path.parent()? != cache
        || path.extension()? != "png"
        || stem.len() != 64
        || !stem.bytes().all(|b| b.is_ascii_hexdigit())
        || !fs::symlink_metadata(cache).ok()?.is_dir()
        || !fs::symlink_metadata(&path).ok()?.is_file()
    {
        return None;
    }
    resolve_local_asset(Some(cache), None, path.file_name()?.to_str()?)
        .filter(|resolved| resolved.file_name() == path.file_name())
}

pub(super) fn load(
    src: &str,
    doc_path: Option<&Path>,
    workspace_root: Option<&Path>,
) -> Option<Picture> {
    if doc_path.is_some_and(plinth_backend::is_remote)
        || workspace_root.is_some_and(plinth_backend::is_remote)
    {
        return None;
    }
    let path = match doc_path {
        Some(doc) => resolve_local_asset(doc.parent(), workspace_root, src)?,
        None => draft_asset(src, workspace_root?)?,
    };
    let mut file = fs::open(&path, 0).ok()?;
    let len = file.metadata.len;
    if len > MAX_EXPORT_ASSET_BYTES || !file.metadata.is_file() || file.metadata.cloud_placeholder {
        return None;
    }
    let mut bytes = Vec::new();
    file.reader()
        .ok()?
        .take(len + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.len() as u64 != len
        || (doc_path.is_none()
            && path.file_stem()?.to_str()? != format!("{:x}", Sha256::digest(&bytes)))
    {
        return None;
    }

    let (pixels, density) = if image::is_svg(&path) {
        // No base directory: nested image references cannot load other files.
        let svg = image::load_svg(std::str::from_utf8(&bytes).ok()?, None, None).ok()?;
        let edge = f64::from(image::PREVIEW_EDGE);
        let scale = (edge / f64::from(svg.width.max(svg.height))).min(1.0);
        let fit = |n: u32| (f64::from(n) * scale).round().max(1.0) as u32;
        (svg.render(fit(svg.width), fit(svg.height)), 1)
    } else {
        (
            image::decode_bytes(&bytes).ok()?,
            image::density(Some(&path), &bytes),
        )
    };
    // Re-encode the decoded pixels only, keeping transparency and discarding
    // source metadata, animation frames, and unrelated trailing data.
    let mut png = Vec::new();
    let mut encoder = png::Encoder::new(&mut png, pixels.width, pixels.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    let mut writer = encoder.write_header().ok()?;
    writer.write_image_data(&pixels.rgba).ok()?;
    writer.finish().ok()?;
    Some(Picture {
        bytes: png,
        width: pixels.width.div_ceil(density),
        height: pixels.height.div_ceil(density),
    })
}

pub(super) fn drawing(id: usize, image_id: usize, pic: &Picture, alt: &str) -> String {
    // Fit within a 6.5-inch text column and leave room for line spacing.
    let scale = (624.0 / f64::from(pic.width))
        .min(900.0 / f64::from(pic.height))
        .min(1.0);
    let emu = |pixels: u32| (f64::from(pixels) * scale * 9525.0).round().max(1.0) as u32;
    let (cx, cy) = (emu(pic.width), emu(pic.height));
    let alt = super::escape(alt);
    format!(
        r#"<w:r><w:drawing><wp:inline>
<wp:extent cx="{cx}" cy="{cy}"/>
<wp:docPr id="{id}" name="Image {id}" descr="{alt}"/>
<wp:cNvGraphicFramePr><a:graphicFrameLocks noChangeAspect="1"/></wp:cNvGraphicFramePr>
<a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/picture">
<pic:pic><pic:nvPicPr><pic:cNvPr id="{id}" name="image{image_id}.png"/><pic:cNvPicPr/></pic:nvPicPr>
<pic:blipFill><a:blip r:embed="rIdImage{image_id}"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill>
<pic:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="{cx}" cy="{cy}"/></a:xfrm>
<a:prstGeom prst="rect"><a:avLst/></a:prstGeom></pic:spPr></pic:pic>
</a:graphicData></a:graphic></wp:inline></w:drawing></w:r>"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn embeds_local_assets_and_only_verified_draft_pastes() {
        let dir = std::env::temp_dir().join(format!("folio-docx-images-{}", std::process::id()));
        let notes = dir.join("notes");
        let cache = dir.join("draft-images");
        fs::create_dir_all(&notes).unwrap();
        fs::create_dir_all(&cache).unwrap();
        let doc = notes.join("doc.md");
        let svg = r#"<svg width="8" height="4"><rect width="4" height="4" fill="red"/></svg>"#;
        fs::write(dir.join("test 图.svg"), svg).unwrap();
        let src = "../test%20图.svg";
        assert!(load(src, Some(&doc), None).is_none());
        assert!(load("https://example.org/img.png", Some(&doc), Some(&dir)).is_none());
        let pic = load(src, Some(&doc), Some(&dir)).unwrap();
        assert_eq!((pic.width, pic.height), (8, 4));
        let pixels = image::decode_bytes(&pic.bytes).unwrap();
        assert_eq!(&pixels.rgba[..4], &[255, 0, 0, 255]);
        assert_eq!(&pixels.rgba[28..32], &[0, 0, 0, 0]);

        let path = cache.join(format!("{:x}.png", Sha256::digest(&pic.bytes)));
        fs::write(&path, &pic.bytes).unwrap();
        let url = path
            .to_string_lossy()
            .replace('\\', "/")
            .replace(' ', "%20");
        assert!(load(&url, None, Some(&cache)).is_some());
        assert!(load(&url, None, Some(&dir)).is_none());
        assert!(load(&url, Some(&doc), Some(&dir)).is_none());
        let mut changed = pic.bytes;
        changed.push(0);
        fs::write(&path, changed).unwrap();
        assert!(load(&url, None, Some(&cache)).is_none());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn drawing_uses_distinct_ids_escaped_alt_and_fitted_extents() {
        for (width, height, cx, cy) in [
            (20, 10, 190500, 95250),
            (1600, 800, 5943600, 2971800),
            (400, 2000, 1714500, 8572500),
        ] {
            let pic = Picture {
                bytes: vec![],
                width,
                height,
            };
            let run = drawing(7, 2, &pic, "A <B> & \"C\"\0");
            let xml = format!(
                r#"<root xmlns:w="w" xmlns:wp="wp" xmlns:pic="pic" xmlns:r="r" xmlns:a="a">{run}</root>"#
            );
            let doc = roxmltree::Document::parse(&xml).unwrap();
            let element = |name: &str| doc.descendants().find(|n| n.has_tag_name(name)).unwrap();
            let props = element("docPr");
            assert_eq!(props.attribute("id"), Some("7"));
            assert!(
                props
                    .attribute("descr")
                    .unwrap()
                    .starts_with("A <B> & \"C\"")
            );
            assert_eq!(element("blip").attribute(("r", "embed")), Some("rIdImage2"));
            for size in [element("extent"), element("ext")] {
                assert_eq!(size.attribute("cx").unwrap(), cx.to_string());
                assert_eq!(size.attribute("cy").unwrap(), cy.to_string());
            }
        }
    }
}

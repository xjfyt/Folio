//! Windows 上与安装程序优先使用同一份本机图标。其余情况复用 Folio 的折角文档。

use std::path::Path;
use std::rc::Rc;

use plinth_preview::image::{Pixels, decode_thumbnail, probe_bytes};

const BUILTIN: &[u8] = include_bytes!("../../../../../release/windows/icons/markdown.ico");

pub(super) fn icon() -> Option<Rc<Pixels>> {
    // 同一 UI 线程的窗口和侧栏行共享结果，绘制时不重复读盘或解码。
    thread_local! {
        static ICON: Option<Rc<Pixels>> = load().map(Rc::new);
    }
    ICON.with(Clone::clone)
}

fn load() -> Option<Pixels> {
    #[cfg(windows)]
    if let Some(icon) = typora_icon() {
        return Some(icon);
    }
    decode(BUILTIN)
}

#[cfg(windows)]
fn typora_icon() -> Option<Pixels> {
    use std::io::Read;
    use std::path::PathBuf;

    // 只查找安装位置，不从打开的文件夹、工作区偏好或文件关联加载图标。
    let root = std::env::var_os("ProgramW6432").or_else(|| std::env::var_os("ProgramFiles"))?;
    let root = PathBuf::from(root);
    if !root.is_absolute() {
        return None;
    }
    let mut file =
        plinth_backend::fs::open(root.join("Typora/resources/assets/file.ico"), 0).ok()?;
    const LIMIT: u64 = 2 * 1024 * 1024;
    let mut bytes = Vec::new();
    if file
        .reader()
        .ok()?
        .take(LIMIT + 1)
        .read_to_end(&mut bytes)
        .ok()? as u64
        > LIMIT
    {
        return None;
    }
    decode(&bytes)
}

fn decode(bytes: &[u8]) -> Option<Pixels> {
    if !bytes.starts_with(&[0, 0, 1, 0]) {
        return None;
    }
    let size = probe_bytes(bytes).ok()?;
    if size.width != size.height || !(16..=512).contains(&size.width) {
        return None;
    }
    let pixels = decode_thumbnail(Path::new("file.ico"), bytes, 32).ok()?;
    pixels
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .any(|p| p[3] > 0)
        .then_some(pixels)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn malformed_icons_are_rejected_and_the_bundled_document_is_visible() {
        assert!(decode(b"not an icon").is_none());
        assert!(decode(&BUILTIN[..18]).is_none());
        let pixels = decode(BUILTIN).unwrap();
        assert_eq!((pixels.width, pixels.height), (32, 32));
        assert!(pixels.rgba.as_chunks::<4>().0.iter().any(|p| p[3] == 0));
        assert!(
            pixels
                .rgba
                .as_chunks::<4>()
                .0
                .iter()
                .any(|p| p[3] == 255 && p[0] < 180)
        );
        assert!(
            pixels
                .rgba
                .as_chunks::<4>()
                .0
                .iter()
                .any(|p| p[3] == 255 && p[0] > 220)
        );
    }
}

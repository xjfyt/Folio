//! `icons` 的测试：提交的 ICO 与 SVG 一致，以及由它转换成的 Windows 资源文件的结构。

use super::*;

#[path = "../../../crates/folio/build_icon.rs"]
mod build_icon;

/// 读取提交在仓库里、嵌入 Windows 可执行文件的 ICO。
fn committed_ico() -> Vec<u8> {
    std::fs::read(root().join("crates/folio-app/assets/folio.ico")).unwrap()
}

#[test]
fn package_icons_use_the_folio_filenames() {
    let out = tempfile::tempdir().unwrap();
    write(out.path()).unwrap();
    let png = std::fs::read(out.path().join("folio.png")).unwrap();
    let ico = std::fs::read(out.path().join("folio.ico")).unwrap();
    assert!(images(&ico).contains(&(0, png.as_slice())));
}

/// 返回 ICO 中各图像的（目录中的边长字节，PNG 数据）。
fn images(ico: &[u8]) -> Vec<(u8, &[u8])> {
    let count = usize::from(u16::from_le_bytes([ico[4], ico[5]]));
    (0..count)
        .map(|i| {
            let entry = &ico[6 + 16 * i..6 + 16 * (i + 1)];
            let long = |at: usize| u32::from_le_bytes(entry[at..at + 4].try_into().unwrap());
            let (size, offset) = (long(8) as usize, long(12) as usize);
            (entry[0], &ico[offset..offset + size])
        })
        .collect()
}

#[test]
fn the_committed_icon_matches_the_svg() {
    let text = std::fs::read_to_string(root().join("crates/folio-app/assets/icon.svg")).unwrap();
    let picture = folio_preview::image::load_svg(&text, None, None).unwrap();
    let ico = committed_ico();
    let images = images(&ico);
    assert_eq!(images.len(), 4);
    for (dimension, bytes) in images {
        let size = if dimension == 0 {
            256
        } else {
            u32::from(dimension)
        };
        let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
            .read_info()
            .unwrap();
        let mut decoded = vec![0; reader.output_buffer_size().unwrap()];
        reader.next_frame(&mut decoded).unwrap();
        // 浮点运算在不同的处理器上有细微差别，允许每个分量差一点。
        let expected = picture.render(size, size).rgba;
        let same = decoded.len() == expected.len()
            && decoded
                .iter()
                .zip(&expected)
                .all(|(a, b)| a.abs_diff(*b) <= 2);
        assert!(
            same,
            "重新生成 crates/folio-app/assets/folio.ico（cargo xtask icons）：{size}"
        );
    }
}

#[test]
fn the_icon_becomes_resources_the_linker_accepts() {
    let ico = committed_ico();
    let res = build_icon::icon_resources(&ico, 1).unwrap();

    // 逐条读出（类型，名称，数据）。
    let mut records = Vec::new();
    let mut at = 0;
    while at < res.len() {
        let long = |at: usize| u32::from_le_bytes(res[at..at + 4].try_into().unwrap());
        let word = |at: usize| u16::from_le_bytes(res[at..at + 2].try_into().unwrap());
        let (size, header) = (long(at) as usize, long(at + 4) as usize);
        assert_eq!(header, 32);
        assert_eq!((word(at + 8), word(at + 12)), (0xffff, 0xffff));
        let data = &res[at + header..at + header + size];
        records.push((word(at + 10), word(at + 14), data));
        at = (at + header + size).next_multiple_of(4);
    }

    // 第一条是全零的文件头，然后是各个尺寸，最后是图标组。
    assert_eq!(records[0], (0, 0, &[][..]));
    let images = images(&ico);
    assert_eq!(records.len(), images.len() + 2);
    for (i, (_, bytes)) in images.iter().enumerate() {
        assert_eq!(records[i + 1], (3, i as u16 + 1, *bytes));
    }
    let (kind, name, group) = *records.last().unwrap();
    assert_eq!((kind, name), (14, 1));
    assert_eq!(group.len(), 6 + 14 * images.len());
    assert_eq!(group[..6], [0, 0, 1, 0, images.len() as u8, 0]);
    // 最后两字节是该尺寸的编号。
    assert_eq!(group[6 + 14 - 2..6 + 14], [1, 0]);
}

#[test]
fn windows_shell_gets_folio_product_executable_and_release_version() {
    let mut res = build_icon::icon_resources(&committed_ico(), 1).unwrap();
    let at = res.len();
    build_icon::append_version_info(&mut res, "2.3.45-beta.7").unwrap();
    let record = &res[at..];
    assert_eq!(record[10..12], 16u16.to_le_bytes()); // RT_VERSION
    let size = u32::from_le_bytes(record[..4].try_into().unwrap()) as usize;
    let info = &record[32..32 + size];
    assert_eq!(
        u16::from_le_bytes(info[..2].try_into().unwrap()) as usize,
        size
    );
    // VS_FIXEDFILEINFO：文件版本的高、低两个 DWORD。
    assert_eq!(info[48..56], [3, 0, 2, 0, 7, 0, 45, 0]);
    let words: Vec<_> = info
        .as_chunks::<2>()
        .0
        .iter()
        .copied()
        .map(u16::from_le_bytes)
        .collect();
    let fields: Vec<_> = String::from_utf16_lossy(&words)
        .split('\0')
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect();
    for (key, value) in [
        ("FileDescription", "Folio"),
        ("ProductName", "Folio"),
        ("OriginalFilename", "Folio.exe"),
        ("InternalName", "Folio"),
        ("ProductVersion", "2.3.45-beta.7"),
    ] {
        assert!(
            fields
                .windows(2)
                .any(|pair| pair[0].ends_with(key) && pair[1] == value),
            "{key}"
        );
    }
}

#[test]
fn a_file_that_is_not_an_icon_is_rejected() {
    assert_eq!(build_icon::icon_resources(b"not an icon", 1), None);
    // 目录项指向文件之外。
    let mut ico = vec![0, 0, 1, 0, 1, 0];
    ico.extend([0; 8]);
    ico.extend(100u32.to_le_bytes());
    ico.extend(22u32.to_le_bytes());
    assert_eq!(build_icon::icon_resources(&ico, 1), None);
}

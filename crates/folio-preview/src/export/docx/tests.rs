use super::*;
use crate::zip::Archive;

fn xml(zip: &Archive<'_>, part: &str) -> String {
    let data = zip.read(part).unwrap().unwrap();
    let xml = String::from_utf8(data).unwrap();
    roxmltree::Document::parse(&xml).unwrap();
    xml
}

#[test]
fn native_docx_is_editable_and_readable_by_the_preview() {
    let source = r#"---
title: private
---
# 中文标题

**粗体** *强调* ~~删除~~ `<xml>&`

> 引用正文

3. 三
   - 子项
4. 四

- [x] 完成
- [ ] 待办

```rust
fn main() {
    println!("Hello");
}
```

| 项目 | 数值 |
|:----|----:|
| 合计 | 12 |
| 空 | |
"#;
    let bytes = render_docx(source, None, None).unwrap();
    let zip = Archive::open(&bytes).unwrap();
    assert_eq!(zip.entry_count(), 6);
    for index in 0..zip.entry_count() {
        xml(&zip, zip.entry_name(index).unwrap());
    }
    let main = xml(&zip, "word/document.xml");
    for value in [
        r#"w:val="Heading1""#,
        r#"w:val="Quote""#,
        r#"w:val="CodeBlock""#,
        "<w:tbl>",
        "<w:b/>",
        "<w:i/>",
        "<w:strike/>",
        "&lt;xml&gt;&amp;",
        r#"<w:ilvl w:val="1"/>"#,
        "☑",
        "☐",
        r#"<w:jc w:val="right"/>"#,
    ] {
        assert!(main.contains(value), "missing {value}");
    }
    assert!(!main.contains("private"));
    assert!(xml(&zip, "word/numbering.xml").contains(r#"<w:startOverride w:val="3"/>"#));
    let read = crate::docx::convert(&bytes).unwrap();
    for text in ["# 中文标题", "粗体", "引用正文", "子项", "合计", "12"] {
        assert!(read.markdown.contains(text), "{text} in {}", read.markdown);
    }
}

#[test]
fn docx_preserves_breaks_and_only_emits_explicit_web_links() {
    let source = "A\u{1}B\nC  \nD\n\n[链接](https://example.org/?a=b&c=d) [路径](file:///test) ![替代文字](https://example.org/picture)";
    let options = ParseOptions {
        preserve_line_breaks: true,
        ..Default::default()
    };
    let bytes = render_docx_with_options(source, None, None, options).unwrap();
    let zip = Archive::open(&bytes).unwrap();
    let main = xml(&zip, "word/document.xml");
    assert_eq!(main.matches("<w:br/>").count(), 2);
    assert!(main.contains("替代文字"));
    let rels = xml(&zip, "word/_rels/document.xml.rels");
    assert_eq!(rels.matches("TargetMode=").count(), 1);
    assert!(rels.contains("https://example.org/?a=b&amp;c=d"));
    assert!(!rels.contains("file:") && !rels.contains("picture"));
}

#[test]
fn docx_embeds_one_copy_per_image_but_unique_drawing_ids() {
    let tmp = std::env::temp_dir().join(format!("folio-docx-render-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    let svg = r#"<svg width="9" height="3"><rect width="9" height="3" fill="blue"/></svg>"#;
    std::fs::write(tmp.join("chart.svg"), svg).unwrap();
    let bytes = render_docx(
        "![图 & 1](chart.svg)\n\n![图2](chart.svg)",
        Some(&tmp.join("note.md")),
        None,
    )
    .unwrap();
    std::fs::remove_file(tmp.join("chart.svg")).unwrap();
    std::fs::remove_dir(tmp).unwrap();
    let zip = Archive::open(&bytes).unwrap();
    let main = xml(&zip, "word/document.xml");
    assert_eq!(main.matches("rIdImage1").count(), 2);
    assert!(main.contains(r#"<wp:docPr id="1""#) && main.contains(r#"<wp:docPr id="2""#));
    assert_eq!(zip.entry_count(), 7);
    let png = zip.read("word/media/image1.png").unwrap().unwrap();
    assert!(png.starts_with(b"\x89PNG"));
    let rels = xml(&zip, "word/_rels/document.xml.rels");
    assert!(rels.contains(r#"Target="media/image1.png""#));
}

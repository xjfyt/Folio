//! `WordprocessingML` 的文档部件、默认样式和列表定义。

use std::fmt::Write as _;

const WORD: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const PKG: &str = "http://schemas.openxmlformats.org/package/2006/relationships";

const TYPES: &str = r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Default Extension="xml" ContentType="application/xml"/>
<Default Extension="png" ContentType="image/png"/>
<Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
<Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/>
<Override PartName="/word/numbering.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.numbering+xml"/>
</Types>"#;

fn styles() -> String {
    let mut xml = format!(
        r#"<w:styles xmlns:w="{WORD}">
<w:style w:type="paragraph" w:default="1" w:styleId="Normal">
<w:name w:val="Normal"/><w:qFormat/>
<w:pPr><w:widowControl/><w:spacing w:after="140" w:line="320" w:lineRule="auto"/></w:pPr>
<w:rPr><w:rFonts w:ascii="Calibri" w:hAnsi="Calibri" w:eastAsia="Microsoft YaHei"/><w:color w:val="243044"/><w:sz w:val="22"/></w:rPr>
</w:style>
<w:style w:type="paragraph" w:styleId="Quote">
<w:name w:val="Quote"/><w:basedOn w:val="Normal"/>
<w:pPr><w:pBdr><w:left w:val="single" w:sz="18" w:space="8" w:color="8FAFCD"/></w:pBdr><w:ind w:left="300"/></w:pPr>
<w:rPr><w:color w:val="536379"/></w:rPr>
</w:style>
<w:style w:type="paragraph" w:styleId="CodeBlock">
<w:name w:val="Code Block"/><w:basedOn w:val="Normal"/>
<w:pPr><w:shd w:val="clear" w:fill="F3F6F9"/><w:spacing w:before="100" w:after="160" w:line="280" w:lineRule="auto"/><w:ind w:left="160" w:right="160"/></w:pPr>
<w:rPr><w:rFonts w:ascii="Consolas" w:hAnsi="Consolas"/><w:sz w:val="20"/></w:rPr>
</w:style>
<w:style w:type="character" w:styleId="Code">
<w:name w:val="Code"/><w:rPr><w:rFonts w:ascii="Consolas" w:hAnsi="Consolas"/><w:sz w:val="20"/><w:shd w:val="clear" w:fill="EDF1F6"/></w:rPr>
</w:style>"#
    );
    for (index, size) in [42, 34, 29, 26, 24, 22].into_iter().enumerate() {
        let level = index + 1;
        let _ = write!(
            xml,
            r#"<w:style w:type="paragraph" w:styleId="Heading{level}">
<w:name w:val="heading {level}"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:qFormat/>
<w:pPr><w:keepNext/><w:keepLines/><w:spacing w:before="260" w:after="140" w:line="280" w:lineRule="auto"/><w:outlineLvl w:val="{index}"/></w:pPr>
<w:rPr><w:b/><w:color w:val="192A40"/><w:sz w:val="{size}"/></w:rPr></w:style>"#
        );
    }
    xml.push_str("</w:styles>");
    xml
}

// 两套多级模板共用。每个列表使用独立的 numId，避免不相邻的有序列表接续编号。
fn numbering(instances: &str) -> String {
    let mut xml = format!(r#"<w:numbering xmlns:w="{WORD}">"#);
    for (id, kind) in [(0, "bullet"), (1, "decimal")] {
        let _ = write!(
            xml,
            r#"<w:abstractNum w:abstractNumId="{id}"><w:multiLevelType w:val="multilevel"/>"#
        );
        for level in 0..9 {
            let left = 420 * (level + 1);
            let symbol = if id == 0 {
                ["•", "◦", "▪"][level % 3].to_owned()
            } else {
                format!("%{}.", level + 1)
            };
            let _ = write!(
                xml,
                r#"<w:lvl w:ilvl="{level}"><w:start w:val="1"/><w:numFmt w:val="{kind}"/><w:lvlText w:val="{symbol}"/><w:lvlJc w:val="left"/>
<w:pPr><w:tabs><w:tab w:val="num" w:pos="{left}"/></w:tabs><w:ind w:left="{left}" w:hanging="360"/></w:pPr></w:lvl>"#
            );
        }
        xml.push_str("</w:abstractNum>");
    }
    let _ = write!(xml, "{instances}</w:numbering>");
    xml
}

pub(super) fn relation(rels: &mut String, id: &str, kind: &str, target: &str, external: bool) {
    let mode = if external {
        r#" TargetMode="External""#
    } else {
        ""
    };
    let target = super::escape(target);
    let _ = write!(
        rels,
        r#"<Relationship Id="{id}" Type="{REL}/{kind}" Target="{target}"{mode}/>"#
    );
}

fn relationships(entries: &str) -> String {
    format!(r#"<Relationships xmlns="{PKG}">{entries}</Relationships>"#)
}

pub(super) fn pack(mut doc: super::Writer) -> std::io::Result<Vec<u8>> {
    let mut root = String::new();
    relation(
        &mut root,
        "rId1",
        "officeDocument",
        "word/document.xml",
        false,
    );
    relation(&mut doc.rels, "rIdStyles", "styles", "styles.xml", false);
    relation(
        &mut doc.rels,
        "rIdNumbering",
        "numbering",
        "numbering.xml",
        false,
    );

    // A4，左右边距各 1273 twips，正文宽度 9360 twips。
    let main = format!(
        r#"<w:document xmlns:w="{WORD}" xmlns:r="{REL}"
xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing"
xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"
xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture"><w:body>{}
<w:sectPr><w:pgSz w:w="11906" w:h="16838"/><w:pgMar w:top="1273" w:right="1273" w:bottom="1273" w:left="1273" w:header="720" w:footer="720" w:gutter="0"/></w:sectPr>
</w:body></w:document>"#,
        doc.body
    );
    let styles = styles();
    let lists = numbering(&doc.instances);
    let root_rels = relationships(&root);
    let rels = relationships(&doc.rels);
    let mut files = vec![
        ("[Content_Types].xml", TYPES.as_bytes(), false),
        ("_rels/.rels", root_rels.as_bytes(), false),
        ("word/document.xml", main.as_bytes(), false),
        ("word/styles.xml", styles.as_bytes(), false),
        ("word/numbering.xml", lists.as_bytes(), false),
        ("word/_rels/document.xml.rels", rels.as_bytes(), false),
    ];
    files.extend(
        doc.pictures
            .iter()
            .map(|(name, picture)| (name.as_str(), picture.bytes.as_slice(), false)),
    );
    crate::zip::write(&files)
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::FileTooLarge, "DOCX"))
}

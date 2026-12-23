//! 将 Markdown 转换为可编辑的 Word 文档，保留标题、段落、列表、表格和内嵌图片。

mod media;
mod parts;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::fmt::Write as _;
use std::io;
use std::path::Path;

use crate::markdown::{ParseOptions, source_events_with};
use pulldown_cmark::{Alignment, Event, Tag, TagEnd};

/// 按默认 Markdown 语法导出 DOCX。路径参数见 [`render_docx_with_options`]。
///
/// # Errors
///
/// 内嵌图片或 ZIP 部件超过限制时返回错误。
pub fn render_docx(
    source: &str,
    doc_path: Option<&Path>,
    workspace_root: Option<&Path>,
) -> io::Result<Vec<u8>> {
    render_docx_with_options(source, doc_path, workspace_root, ParseOptions::default())
}

/// 在内存中生成 DOCX。已保存文稿以文件路径和可选工作区根目录解析图片。
/// 未保存文稿的 `doc_path` 为 `None`，此时 `workspace_root` 仅可传入应用管理的
/// 草稿图片目录 `draft-images`。不下载远程资源，无法加载的图片保留替代文字。
///
/// # Errors
///
/// 图片超过 512 张、累计 PNG 超过 128 MiB 或 ZIP 无法封装时返回错误。
pub fn render_docx_with_options(
    source: &str,
    doc_path: Option<&Path>,
    workspace_root: Option<&Path>,
    options: ParseOptions,
) -> io::Result<Vec<u8>> {
    let (_, markdown) = super::split_front_matter(source);
    let options = options.effective();
    let mut events = source_events_with(markdown, options).map(|(event, _)| event);
    let mut doc = Writer::default();
    while let Some(event) = events.next() {
        match event {
            Event::Start(Tag::Image { dest_url, .. }) => {
                let mut alt = String::new();
                let mut nested = 0;
                for e in events.by_ref() {
                    match e {
                        Event::Start(Tag::Image { .. }) => nested += 1,
                        Event::End(TagEnd::Image) if nested == 0 => break,
                        Event::End(TagEnd::Image) => nested -= 1,
                        Event::Text(s)
                        | Event::Code(s)
                        | Event::InlineMath(s)
                        | Event::DisplayMath(s) => alt.push_str(&s),
                        Event::HardBreak | Event::SoftBreak => alt.push(' '),
                        _ => {}
                    }
                }
                doc.image(&dest_url, &alt, doc_path, workspace_root)?;
            }
            Event::Start(tag) => doc.start(tag),
            Event::End(tag) => doc.end(tag),
            Event::Text(s) => doc.text(&s, false),
            Event::Code(s) => doc.text(&s, true),
            Event::InlineMath(s) => doc.text(&format!("${s}$"), false),
            Event::DisplayMath(s) => doc.text(&format!("$${s}$$"), false),
            Event::SoftBreak if !options.preserve_line_breaks => doc.text(" ", false),
            Event::HardBreak | Event::SoftBreak => doc.text("\n", false),
            Event::Rule => {
                doc.flush();
                doc.body.push_str(r#"<w:p><w:pPr><w:pBdr><w:bottom w:val="single" w:sz="6" w:space="2" w:color="CBD5E1"/></w:pBdr></w:pPr></w:p>"#);
            }
            Event::TaskListMarker(done) => {
                doc.task = true;
                doc.text(if done { "☑ " } else { "☐ " }, false);
            }
            Event::FootnoteReference(label) => doc.text(&format!("[{label}]"), false),
            Event::InlineHtml(tag)
                if matches!(
                    tag.to_ascii_lowercase().as_str(),
                    "<br>" | "<br/>" | "<br />"
                ) =>
            {
                doc.text("\n", false)
            }
            // 原始 HTML 作为纯文本，不生成活动内容或额外关系。
            Event::Html(s) | Event::InlineHtml(s) => doc.text(&s, false),
        }
    }
    doc.flush();
    if doc.body.is_empty() || doc.body.ends_with("</w:tbl>") {
        doc.body.push_str("<w:p/>");
    }
    parts::pack(doc)
}

fn escape(text: &str) -> String {
    let mut xml = super::escape_html_attr(text);
    // XML 1.0 permits tab, CR and LF, but excludes the remaining C0 controls.
    xml.retain(|c| {
        matches!(c, '\t' | '\r' | '\n') || (c >= ' ' && !matches!(c, '\u{fffe}' | '\u{ffff}'))
    });
    xml
}

struct List {
    id: usize,
    level: usize,
    first_paragraph: bool,
}

#[derive(Default)]
struct Writer {
    body: String,
    runs: String,
    style: String,
    quotes: usize,
    bold: usize,
    italic: usize,
    strike: usize,
    scripts: Vec<&'static str>,
    link: Option<usize>,
    links: usize,
    rels: String,
    lists: Vec<List>,
    list_count: usize,
    instances: String,
    task: bool,
    columns: Vec<Alignment>,
    column: usize,
    header: bool,
    pictures: Vec<(String, media::Picture)>,
    image_ids: HashMap<String, usize>,
    drawings: usize,
    image_bytes: usize,
}

impl Writer {
    fn start(&mut self, tag: Tag<'_>) {
        match tag {
            Tag::Heading { level, .. } => {
                self.flush();
                self.style = format!("Heading{}", level as usize);
            }
            Tag::BlockQuote(_) => {
                self.flush();
                self.quotes += 1;
            }
            Tag::CodeBlock(_) => {
                self.flush();
                self.style = "CodeBlock".into();
            }
            Tag::List(start) => {
                self.flush();
                self.list_count += 1;
                let id = self.list_count;
                let template = usize::from(start.is_some());
                let level = self.lists.len().min(8);
                let _ = write!(
                    self.instances,
                    r#"<w:num w:numId="{id}"><w:abstractNumId w:val="{template}"/>"#
                );
                if let Some(start) = start {
                    let _ = write!(
                        self.instances,
                        r#"<w:lvlOverride w:ilvl="{level}"><w:startOverride w:val="{start}"/></w:lvlOverride>"#
                    );
                }
                self.instances.push_str("</w:num>");
                self.lists.push(List {
                    id,
                    level,
                    first_paragraph: false,
                });
            }
            Tag::Item => {
                if let Some(list) = self.lists.last_mut() {
                    list.first_paragraph = true;
                }
            }
            Tag::Table(alignments) => self.table(alignments),
            Tag::TableHead | Tag::TableRow => {
                self.column = 0;
                self.body.push_str("<w:tr>");
                if matches!(tag, Tag::TableHead) {
                    self.header = true;
                    self.body.push_str("<w:trPr><w:tblHeader/></w:trPr>");
                }
            }
            Tag::TableCell => {
                self.body.push_str("<w:tc>");
                if self.header {
                    self.body
                        .push_str(r#"<w:tcPr><w:shd w:val="clear" w:fill="E9F0F8"/></w:tcPr>"#);
                }
            }
            Tag::Strong => self.bold += 1,
            Tag::Emphasis => self.italic += 1,
            Tag::Strikethrough => self.strike += 1,
            Tag::Superscript => self.scripts.push("superscript"),
            Tag::Subscript => self.scripts.push("subscript"),
            Tag::Link { dest_url, .. } => self.hyperlink(&dest_url),
            Tag::FootnoteDefinition(label) => {
                self.flush();
                self.text(&format!("[{label}] "), false);
            }
            _ => {}
        }
    }

    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Paragraph
            | TagEnd::Heading(_)
            | TagEnd::CodeBlock
            | TagEnd::HtmlBlock
            | TagEnd::FootnoteDefinition => self.flush(),
            TagEnd::Item => {
                if self.lists.last().is_some_and(|list| list.first_paragraph) {
                    self.paragraph();
                } else {
                    self.flush();
                }
            }
            TagEnd::BlockQuote(_) => {
                self.flush();
                self.quotes -= 1;
            }
            TagEnd::List(_) => {
                self.flush();
                self.lists.pop();
            }
            TagEnd::Strong => self.bold -= 1,
            TagEnd::Emphasis => self.italic -= 1,
            TagEnd::Strikethrough => self.strike -= 1,
            TagEnd::Subscript | TagEnd::Superscript => {
                self.scripts.pop();
            }
            TagEnd::Link => self.link = None,
            TagEnd::TableCell => {
                self.paragraph();
                self.column += 1;
                self.body.push_str("</w:tc>");
            }
            TagEnd::TableHead | TagEnd::TableRow => {
                self.header = false;
                self.body.push_str("</w:tr>");
            }
            TagEnd::Table => {
                self.body.push_str("</w:tbl>");
                self.columns.clear();
            }
            _ => {}
        }
    }

    fn table(&mut self, columns: Vec<Alignment>) {
        self.flush();
        self.columns = columns;
        self.body
            .push_str(r#"<w:tbl><w:tblPr><w:tblW w:w="5000" w:type="pct"/><w:tblBorders>"#);
        for side in ["top", "left", "bottom", "right", "insideH", "insideV"] {
            let _ = write!(
                self.body,
                r#"<w:{side} w:val="single" w:sz="5" w:color="D0DAE6"/>"#
            );
        }
        self.body.push_str(r#"</w:tblBorders><w:tblCellMar><w:top w:w="90" w:type="dxa"/><w:left w:w="120" w:type="dxa"/><w:bottom w:w="90" w:type="dxa"/><w:right w:w="120" w:type="dxa"/></w:tblCellMar></w:tblPr><w:tblGrid>"#);
        for _ in &self.columns {
            let _ = write!(
                self.body,
                r#"<w:gridCol w:w="{}"/>"#,
                9360 / self.columns.len()
            );
        }
        self.body.push_str("</w:tblGrid>");
    }

    fn flush(&mut self) {
        if !self.runs.is_empty() || !self.style.is_empty() {
            self.paragraph();
        }
    }

    // 等到段末再输出属性，紧凑列表没有 Paragraph 事件，任务标记也可能晚于段首。
    fn paragraph(&mut self) {
        self.body.push_str("<w:p><w:pPr>");
        if !self.style.is_empty() {
            let _ = write!(self.body, r#"<w:pStyle w:val="{}"/>"#, self.style);
        } else if self.quotes > 0 {
            self.body.push_str(r#"<w:pStyle w:val="Quote"/>"#);
        }
        if let Some(align) = self.columns.get(self.column) {
            let value = match align {
                Alignment::Center => "center",
                Alignment::Right => "right",
                _ => "left",
            };
            let _ = write!(
                self.body,
                r#"<w:spacing w:after="0"/><w:jc w:val="{value}"/>"#
            );
        } else if let Some(list) = self.lists.last_mut() {
            if list.first_paragraph && !self.task {
                let _ = write!(
                    self.body,
                    r#"<w:numPr><w:ilvl w:val="{}"/><w:numId w:val="{}"/></w:numPr>"#,
                    list.level, list.id
                );
            } else {
                let _ = write!(
                    self.body,
                    r#"<w:ind w:left="{}"/>"#,
                    420 * (list.level + usize::from(!self.task))
                );
            }
            list.first_paragraph = false;
        }
        self.body.push_str("</w:pPr>");
        if self.style == "CodeBlock" && self.runs.ends_with("<w:br/></w:r>") {
            self.runs.truncate(self.runs.len() - "<w:br/></w:r>".len());
            self.runs.push_str("</w:r>");
        }
        self.body.push_str(&self.runs);
        self.body.push_str("</w:p>");
        self.runs.clear();
        self.style.clear();
        self.task = false;
    }

    fn text(&mut self, text: &str, code: bool) {
        let dst = &mut self.runs;
        if let Some(id) = self.link {
            let _ = write!(dst, r#"<w:hyperlink r:id="rIdLink{id}">"#);
        }
        dst.push_str("<w:r><w:rPr>");
        if code {
            dst.push_str(r#"<w:rStyle w:val="Code"/>"#);
        }
        if self.bold > 0 || self.header {
            dst.push_str("<w:b/>");
        }
        if self.italic > 0 {
            dst.push_str("<w:i/>");
        }
        if self.strike > 0 {
            dst.push_str("<w:strike/>");
        }
        if self.link.is_some() {
            dst.push_str(r#"<w:color w:val="2466A8"/><w:u w:val="single"/>"#);
        }
        if let Some(script) = self.scripts.last() {
            let _ = write!(dst, r#"<w:vertAlign w:val="{script}"/>"#);
        }
        dst.push_str("</w:rPr>");
        for part in text.split_inclusive(['\n', '\t']) {
            let content = part.trim_end_matches(['\n', '\t', '\r']);
            if !content.is_empty() {
                let _ = write!(
                    dst,
                    r#"<w:t xml:space="preserve">{}</w:t>"#,
                    escape(content)
                );
            }
            if part.ends_with('\n') {
                dst.push_str("<w:br/>");
            } else if part.ends_with('\t') {
                dst.push_str("<w:tab/>");
            }
        }
        dst.push_str("</w:r>");
        if self.link.is_some() {
            dst.push_str("</w:hyperlink>");
        }
    }

    fn hyperlink(&mut self, dest: &str) {
        // Word 可打开文件、网络共享等外部关系。只允许显式的网页与通信协议。
        let dest = dest.trim();
        if !super::sanitize_link_url(dest)
            || !dest.split_once(':').is_some_and(|(scheme, _)| {
                ["http", "https", "mailto", "tel"]
                    .iter()
                    .any(|s| s.eq_ignore_ascii_case(scheme))
            })
        {
            return;
        }
        let mut target = String::new();
        for byte in dest.bytes() {
            if byte.is_ascii_graphic()
                && !matches!(
                    byte,
                    b'"' | b'<' | b'>' | b'\\' | b'{' | b'}' | b'|' | b'^' | b'`'
                )
            {
                target.push(char::from(byte));
            } else {
                let _ = write!(target, "%{byte:02X}");
            }
        }
        self.links += 1;
        self.link = Some(self.links);
        parts::relation(
            &mut self.rels,
            &format!("rIdLink{}", self.links),
            "hyperlink",
            &target,
            true,
        );
    }

    fn image(
        &mut self,
        src: &str,
        alt: &str,
        doc_path: Option<&Path>,
        workspace_root: Option<&Path>,
    ) -> io::Result<()> {
        let id = if let Some(&id) = self.image_ids.get(src) {
            id
        } else if let Some(picture) = media::load(src, doc_path, workspace_root) {
            self.image_bytes = self.image_bytes.saturating_add(picture.bytes.len());
            if self.pictures.len() >= 512 || self.image_bytes > 128 * 1024 * 1024 {
                return Err(io::Error::new(
                    io::ErrorKind::FileTooLarge,
                    plinth_i18n::t!("preview-image-too-large"),
                ));
            }
            let id = self.pictures.len() + 1;
            let name = format!("media/image{id}.png");
            parts::relation(
                &mut self.rels,
                &format!("rIdImage{id}"),
                "image",
                &name,
                false,
            );
            self.pictures.push((format!("word/{name}"), picture));
            self.image_ids.insert(src.to_owned(), id);
            id
        } else {
            self.text(if alt.is_empty() { "🖼" } else { alt }, false);
            return Ok(());
        };
        self.drawings += 1;
        self.runs.push_str(&media::drawing(
            self.drawings,
            id,
            &self.pictures[id - 1].1,
            alt,
        ));
        Ok(())
    }
}

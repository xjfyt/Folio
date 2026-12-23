//! 未命名笔记使用状态目录中的临时图片。撤销、热退出备份和放弃草稿都可能再次引用
//! 原链接，因此成功保存时也不删除原图。相同内容只保存一份。

use std::collections::HashMap;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use plinth_backend::fs;
use plinth_core::Change;
use plinth_editor::{DocumentId, FileRevision, paste};
use plinth_i18n::t;
use plinth_preview::links::{local_target, normalize_path};
use plinth_preview::note_links::{DestinationSyntax, ReferenceKind, RewriteScope, rewrite_targets};

use super::{App, local_stamp, note_io};

const DIR: &str = "draft-images";
// 与位图预览的单文件读取上限相同，也限制被意外替换的草稿图片。
const IMAGE_LIMIT: u64 = 256 << 20;

fn unavailable() -> io::Error {
    io::Error::other(t!("editor-paste-image-draft-unavailable"))
}

fn changed() -> io::Error {
    io::Error::other(t!("editor-paste-image-draft-changed"))
}

fn check_directory(dir: &Path) -> io::Result<()> {
    if !fs::symlink_metadata(dir)?.is_dir() {
        return Err(unavailable());
    }
    Ok(())
}

pub(super) fn stage(png: &[u8]) -> io::Result<paste::Snippet> {
    if png.len() as u64 > IMAGE_LIMIT {
        return Err(io::Error::other(t!("preview-image-too-large")));
    }
    let dir = App::draft_images_dir().ok_or_else(unavailable)?;
    plinth_config::files::ensure_private_dir(&dir)?;
    check_directory(&dir)?;
    let revision = FileRevision::of(png);
    let path = dir.join(format!("{}.png", revision.hex()));
    match fs::create_new(&path, png) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            if !fs::symlink_metadata(&path)?.is_file()
                || FileRevision::read(&path, png.len() as u64)? != revision
            {
                return Err(changed());
            }
        }
        Err(e) => return Err(e),
    }
    let url = paste::percent_encode_link_path(&paste::raw_link_path(None, None, &path));
    Ok(paste::Snippet {
        text: format!("![image]({url})"),
        placeholder: Some(2..7),
    })
}

/// 仅接受私有目录内用自身摘要命名的普通文件。文稿中的任意绝对路径都不能作为复制指令。
fn read_image(path: &Path) -> io::Result<Vec<u8>> {
    if !fs::symlink_metadata(path).is_ok_and(|m| m.is_file() && !m.cloud_placeholder) {
        return Err(changed());
    }
    let mut file = fs::open(path, 0)?;
    let len = file.metadata.len;
    if !file.metadata.is_file() || file.metadata.cloud_placeholder || len > IMAGE_LIMIT {
        return Err(changed());
    }
    let mut bytes = Vec::with_capacity(len as usize);
    file.reader()?.take(len + 1).read_to_end(&mut bytes)?;
    let name = format!("{}.png", FileRevision::of(&bytes).hex());
    if bytes.len() as u64 != len || path.file_name().and_then(|s| s.to_str()) != Some(name.as_str())
    {
        return Err(changed());
    }
    Ok(bytes)
}

/// 工作区配置不能把临时图片引到目录外，也不能沿已有链接写入。
fn check_folder(root: &Path, folder: &Path) -> io::Result<()> {
    let denied = || io::Error::other(t!("editor-paste-image-draft-folder"));
    let relative = folder.strip_prefix(root).map_err(|_| denied())?;
    let mut current = root.to_path_buf();
    for part in relative {
        if part.eq_ignore_ascii_case(std::ffi::OsStr::new(".plinth")) {
            return Err(denied());
        }
        current.push(part);
        match fs::symlink_metadata(&current) {
            Ok(m) if m.is_dir() => {}
            Ok(_) => return Err(denied()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

impl App {
    pub(crate) fn draft_images_dir() -> Option<PathBuf> {
        let dir = plinth_config::files::state_dir()?.join(DIR);
        (dir.is_absolute() && dir.to_str().is_some()).then_some(dir)
    }

    /// 调用方持有目标文稿的工作区锁。另一个工作区中的用户指定附件目录另行加锁。
    pub(in crate::app) fn save_as_with_draft_images(
        &mut self,
        id: DocumentId,
        path: PathBuf,
    ) -> io::Result<()> {
        let doc = self.editor.document(id).ok_or_else(changed)?;
        let draft = doc.path.as_ref().is_none_or(|p| {
            self.discarded_drafts_dir()
                .as_deref()
                .is_some_and(|dir| p.parent() == Some(dir))
        });
        let rope = doc.text().rope().filter(|_| draft);
        let text = rope.map(ToString::to_string);
        let dir = Self::draft_images_dir();
        let mut images = Vec::new();
        if let (Some(text), Some(dir)) = (&text, &dir)
            && text.contains(DIR)
        {
            for dest in rewrite_targets(text, RewriteScope::Document) {
                if dest.syntax == DestinationSyntax::Markdown
                    && dest.kind == ReferenceKind::Image
                    && let Some(src) = local_target(None, dest.url_path())
                    && src.parent() == Some(dir)
                    && src.extension().is_some_and(|ext| ext == "png")
                    && src
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .is_some_and(|s| s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit()))
                {
                    let start = rope.ok_or_else(changed)?.byte_to_char(dest.source.start);
                    images.push((dest, src, start));
                }
            }
        }
        if images.is_empty() {
            return self
                .editor
                .document_mut(id)
                .ok_or_else(changed)?
                .save_as(path);
        }
        let text = text.ok_or_else(changed)?;
        check_directory(&dir.ok_or_else(unavailable)?)?;
        let root = self.workspace_folder_of(&path);
        let project = root
            .as_ref()
            .and(self.panels.project_image_folder.as_deref());
        let folder = match project {
            Some(setting) => paste::workspace_image_folder(root.as_deref(), &path, setting),
            None => paste::image_folder(&path, self.config.markdown_image_folder.as_deref()),
        };
        let folder = normalize_path(&folder).ok_or_else(unavailable)?;
        if let Some(root) = root.as_deref().filter(|_| project.is_some()) {
            check_folder(root, &folder)?;
        }
        let owner = self.workspace_folder_of(&folder);
        let extra = owner.as_deref().filter(|&r| Some(r) != root.as_deref());
        let name = paste::image_name(&path, self.effective_image_name(), local_stamp);
        if cfg!(windows) && name.contains(':') {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let style = self.effective_image_path_style();
        let escape = self.effective_image_escape_url();
        let doc = self.editor.document_mut(id).ok_or_else(changed)?;
        let mut created = Vec::new();
        let result = note_io::with_write_locks(extra, || {
            doc.save_draft_as(path.clone(), || {
                let mut changes = Vec::new();
                let mut copied = HashMap::new();
                for (dest, src, start) in images {
                    let asset = match copied.entry(src) {
                        std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
                        std::collections::hash_map::Entry::Vacant(entry) => {
                            let bytes = read_image(entry.key())?;
                            if let Some(root) = owner.as_deref() {
                                check_folder(root, &folder)?;
                            }
                            let asset = paste::save_image(&folder, &name, &bytes)?;
                            created.push(asset.clone());
                            entry.insert(asset)
                        }
                    };
                    let mut inserted = paste::format_link_target_escaped(
                        path.parent(),
                        root.as_deref(),
                        asset,
                        style,
                        escape,
                    );
                    let end = inserted.len() - usize::from(inserted.starts_with('<'));
                    inserted.insert_str(end, dest.suffix(&text));
                    changes.push(Change {
                        start,
                        removed: text[dest.source].to_owned(),
                        inserted,
                    });
                }
                changes.reverse();
                Ok(changes)
            })
        });
        if !created.is_empty() {
            created.extend((path.parent() != Some(&folder)).then_some(folder));
            self.files_created(created);
        }
        result
    }
}

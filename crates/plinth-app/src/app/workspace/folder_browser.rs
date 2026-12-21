//! The Files tab lists just one directory. It never mounts the directory, reads
//! project settings, starts a watcher, or changes the editor's permission scope.

use super::note_io::NoteReadError;
use super::scan::ScanReport;
use super::*;
use plinth_backend::fs;
use plinth_i18n::t;
use std::io;

pub(crate) struct Folder {
    pub(crate) path: PathBuf,
    pub(crate) entries: Vec<Entry>,
}

pub(crate) struct Entry {
    pub(crate) path: PathBuf,
    pub(crate) directory: bool,
}

impl Folder {
    fn read(
        path: &Path,
        excludes: &[String],
        show_hidden: bool,
        all_files: bool,
        report: &mut ScanReport,
    ) -> io::Result<Self> {
        const LIMIT: usize = 4096;
        let path = plinth_config::files::canonicalize(path)?;
        // A virtual remote path must never be inspected as a local directory
        // when building ignore matchers or walking to its parent.
        if plinth_backend::is_remote(&path) {
            return Err(io::Error::other(t!("browser-local-only")));
        }
        if fs::metadata(&path)?.cloud_placeholder {
            return Err(io::Error::other(t!("browser-cloud-folder")));
        }
        let mut visible = plinth_editor::search_filter(&path, excludes);
        let mut entries = Vec::new();
        for (index, item) in fs::read_dir(&path)?.enumerate() {
            if index == LIMIT {
                report.truncated_at = Some(LIMIT);
                break;
            }
            let item = match item {
                Ok(item) => item,
                Err(error) => {
                    report.record(&path, NoteReadError::Io(error));
                    continue;
                }
            };
            let name = Path::new(&item.name);
            let directory = item.kind.is_dir();
            if name.file_name() != Some(item.name.as_os_str())
                || (!show_hidden && name.as_os_str().to_string_lossy().starts_with('.'))
                || !(directory
                    || item.kind.is_file()
                        && (all_files || plinth_preview::markdown::is_markdown(name)))
                || !visible(name, directory)
            {
                continue;
            }
            let child = item.path();
            match fs::symlink_metadata(&child) {
                Ok(meta) if meta.cloud_placeholder => {
                    report.record(&child, NoteReadError::CloudPlaceholder);
                }
                Ok(meta) if meta.kind == item.kind => entries.push(Entry {
                    path: child,
                    directory,
                }),
                Ok(_) => report.record(&child, NoteReadError::NotFile),
                Err(error) => report.record(&child, NoteReadError::Io(error)),
            }
        }
        entries.sort_by_cached_key(|entry| {
            (
                !entry.directory,
                plinth_editor::display_name(&entry.path).to_lowercase(),
            )
        });
        Ok(Self { path, entries })
    }
}

impl App {
    pub(crate) fn browse_folder(&mut self, path: PathBuf) -> bool {
        if self.editor.active().is_none() {
            self.ensure_default_home_tab();
        }
        if !self.load_browser_folder(&path) {
            return false;
        }
        self.show_files();
        self.focus = Focus::Editor;
        self.relayout();
        true
    }

    // Re-read the list on filter changes without activating the Files tab
    // or stealing focus from a settings field.
    pub(in crate::app) fn refresh_browser_filters(&mut self) {
        if let Some(folder) = &self.panels.sidebar.browser {
            let path = folder.path.clone();
            self.load_browser_folder(&path);
            self.relayout();
        }
    }

    fn load_browser_folder(&mut self, path: &Path) -> bool {
        let mut report = ScanReport::default();
        let folder = match Folder::read(
            path,
            self.effective_file_filters().1,
            self.config.files_show_hidden == Some(true),
            self.config.files_visibility == Some(plinth_config::FileTreeVisibility::All),
            &mut report,
        ) {
            Ok(folder) => folder,
            Err(error) => {
                self.notify(
                    NoticeKind::Error,
                    t!(
                        "workspace-open-folder-failed",
                        name = plinth_editor::display_name(path),
                        error = error.to_string()
                    ),
                );
                return false;
            }
        };
        self.panels.sidebar.browser = Some(folder);
        self.panels.tree.scroll = 0.0;
        let mut warnings = Vec::new();
        if let Some(limit) = report.truncated_at.take() {
            warnings.push(t!("browser-limit", limit = limit));
        }
        if let Some(warning) = report.warning(t!("browser-incomplete")) {
            warnings.push(warning);
        }
        if !warnings.is_empty() {
            self.notify(NoticeKind::Warning, warnings.join("\n"));
        }
        true
    }

    pub(super) fn open_browser_entry(&mut self, index: usize) {
        let Some(entry) = self
            .panels
            .sidebar
            .browser
            .as_ref()
            .and_then(|folder| folder.entries.get(index))
        else {
            return;
        };
        // A listed file can have been replaced by a symlink or an online-only
        // placeholder between painting the sidebar and clicking it.
        let path = entry.path.clone();
        if !fs::symlink_metadata(&path).is_ok_and(|meta| {
            !meta.cloud_placeholder
                && if entry.directory {
                    meta.is_dir()
                } else {
                    meta.is_file()
                }
        }) || plinth_config::files::canonicalize(&path).as_deref().ok() != Some(path.as_path())
        {
            self.notify(NoticeKind::Warning, t!("browser-entry-changed"));
            return;
        }
        if entry.directory {
            self.browse_folder(path);
        } else {
            self.open_path(&path);
            self.note_opened_file(&path);
        }
    }
}

//! The Files tab lists directories on demand. It never mounts the directory, reads
//! project settings, starts a watcher, or changes the editor's permission scope.

use super::note_io::NoteReadError;
use super::scan::ScanReport;
use super::*;
use plinth_backend::fs;
use plinth_i18n::t;
use std::collections::HashSet;
use std::io;

pub(crate) struct Folder {
    pub(crate) path: PathBuf,
    // Visible rows in preorder. Each expanded branch occupies one contiguous range.
    pub(crate) entries: Vec<Entry>,
}

pub(crate) struct Entry {
    pub(crate) path: PathBuf,
    pub(crate) directory: bool,
    pub(crate) depth: usize,
    pub(crate) expanded: bool,
}

impl Folder {
    fn children(
        path: &Path,
        depth: usize,
        show_hidden: bool,
        all_files: bool,
        mut visible: impl FnMut(&Path, bool) -> bool,
        report: &mut ScanReport,
    ) -> io::Result<Vec<Entry>> {
        const LIMIT: usize = 4096;
        let mut entries = Vec::new();
        for (index, item) in fs::read_dir(path)?.enumerate() {
            if index == LIMIT {
                report.truncated_at = Some(LIMIT);
                break;
            }
            let item = match item {
                Ok(item) => item,
                Err(error) => {
                    report.record(path, NoteReadError::Io(error));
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
            {
                continue;
            }
            let child = item.path();
            // On Unix the reserved virtual path prefix can start below a local parent.
            if plinth_backend::is_remote(&child) {
                report.record(&child, NoteReadError::NotFile);
                continue;
            }
            if !visible(&child, directory) {
                continue;
            }
            match fs::symlink_metadata(&child) {
                Ok(meta) if meta.cloud_placeholder => {
                    report.record(&child, NoteReadError::CloudPlaceholder);
                }
                Ok(meta) if meta.kind == item.kind => entries.push(Entry {
                    path: child,
                    directory,
                    depth,
                    expanded: false,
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
        Ok(entries)
    }

    fn collapse(&mut self, index: usize) {
        self.entries[index].expanded = false;
        let depth = self.entries[index].depth;
        let start = index + 1;
        let count = self.entries[start..]
            .iter()
            .take_while(|e| e.depth > depth)
            .count();
        self.entries.drain(start..start + count);
    }
}

impl App {
    fn read_browser_rows(
        &self,
        root: &Path,
        path: &Path,
        depth: usize,
        previous: Option<&Folder>,
        report: &mut ScanReport,
    ) -> io::Result<Vec<Entry>> {
        // Check the root before constructing ignore matchers, even on refresh.
        if plinth_backend::is_remote(root) {
            return Err(io::Error::other(t!("browser-local-only")));
        }
        if previous.is_some() && plinth_config::files::canonicalize(path)? != path {
            return Err(io::Error::other(t!("browser-entry-changed")));
        }
        if fs::symlink_metadata(path)?.cloud_placeholder {
            return Err(io::Error::other(t!("browser-cloud-folder")));
        }
        let mut visible = plinth_editor::search_filter(root, self.effective_file_filters().1);
        let mut children = |dir: &Path, depth, report: &mut ScanReport| {
            Folder::children(
                dir,
                depth,
                self.config.files_show_hidden == Some(true),
                self.config.files_visibility == Some(plinth_config::FileTreeVisibility::All),
                |child, directory| {
                    child
                        .strip_prefix(root)
                        .is_ok_and(|rel| visible(rel, directory))
                },
                report,
            )
        };
        let mut pending = children(path, depth, report)?;
        let Some(previous) = previous else {
            return Ok(pending);
        };
        let expanded: HashSet<_> = previous
            .entries
            .iter()
            .filter(|e| e.expanded)
            .map(|e| e.path.as_path())
            .collect();
        // Refresh by path, never by the old row number. Only descend through
        // directories still present and visible under the current filters.
        pending.reverse();
        let mut rows = Vec::new();
        while let Some(mut entry) = pending.pop() {
            if entry.directory && expanded.contains(entry.path.as_path()) {
                let dir = &entry.path;
                if plinth_config::files::canonicalize(dir).as_ref().ok() != Some(dir) {
                    report.record(dir, NoteReadError::NotFile);
                } else {
                    match children(dir, entry.depth + 1, report) {
                        Ok(items) => {
                            entry.expanded = true;
                            pending.extend(items.into_iter().rev());
                        }
                        Err(error) => report.record(dir, NoteReadError::Io(error)),
                    }
                }
            }
            rows.push(entry);
        }
        Ok(rows)
    }

    pub(crate) fn browse_folder(&mut self, path: PathBuf) -> bool {
        if self.editor.active().is_none() {
            self.ensure_default_home_tab();
        }
        let mut report = ScanReport::default();
        let result = plinth_config::files::canonicalize(&path).and_then(|path| {
            let entries = self.read_browser_rows(&path, &path, 0, None, &mut report)?;
            Ok(Folder { path, entries })
        });
        let Some(folder) = self.browser_scan_result(&path, result, report) else {
            return false;
        };
        self.panels.sidebar.browser = Some(folder);
        self.panels.tree.scroll = 0.0;
        self.show_files();
        self.focus = Focus::Editor;
        self.relayout();
        true
    }

    // Re-read the list on filter changes without activating the Files tab
    // or stealing focus from a settings field.
    pub(in crate::app) fn refresh_browser_filters(&mut self) {
        let Some(folder) = &self.panels.sidebar.browser else {
            return;
        };
        let path = folder.path.clone();
        let mut report = ScanReport::default();
        let result = self.read_browser_rows(&path, &path, 0, Some(folder), &mut report);
        if let Some(entries) = self.browser_scan_result(&path, result, report) {
            self.panels.sidebar.browser = Some(Folder { path, entries });
            self.relayout();
            self.clamp_tree_scroll();
            self.request_redraw();
        }
    }

    fn browser_scan_result<T>(
        &mut self,
        path: &Path,
        result: io::Result<T>,
        mut report: ScanReport,
    ) -> Option<T> {
        let listing = match result {
            Ok(listing) => listing,
            Err(error) => {
                self.notify(
                    NoticeKind::Error,
                    t!(
                        "workspace-open-folder-failed",
                        name = plinth_editor::display_name(path),
                        error = error.to_string()
                    ),
                );
                return None;
            }
        };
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
        Some(listing)
    }

    pub(super) fn open_browser_entry(&mut self, index: usize) {
        let Some(folder) = &self.panels.sidebar.browser else {
            return;
        };
        let Some(entry) = folder.entries.get(index) else {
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
        if !entry.directory {
            self.open_path(&path);
            self.note_opened_file(&path);
            return;
        }
        let children = if entry.expanded {
            None
        } else {
            let mut report = ScanReport::default();
            let result =
                self.read_browser_rows(&folder.path, &path, entry.depth + 1, None, &mut report);
            let Some(items) = self.browser_scan_result(&path, result, report) else {
                return;
            };
            Some(items)
        };
        let Some(folder) = &mut self.panels.sidebar.browser else {
            return;
        };
        if let Some(items) = children {
            folder.entries[index].expanded = true;
            folder.entries.splice(index + 1..index + 1, items);
        } else {
            folder.collapse(index);
        }
        self.relayout();
        self.clamp_tree_scroll();
        self.request_redraw();
    }
}

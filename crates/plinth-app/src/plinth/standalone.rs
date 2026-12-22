//! 无侧栏、无标签栏、无状态栏的纯净独立文档窗口管理。

use std::path::PathBuf;

use winit::application::ApplicationHandler;
use winit::event_loop::ActiveEventLoop;

use plinth_config::{ExternalFileOpen, State};
use plinth_editor::Editor;

use crate::app::App;
use crate::bench::Bench;
use crate::cli::Target;

use super::{Plinth, WindowKey};

/// 外部文件／目录唤起时的窗口分配方案。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ExternalOpenPlan {
    /// 在已有窗口打开。
    ExistingWindow(WindowKey),
    /// 新建普通文稿窗口。
    NewWindow,
    /// 按纯净独立文档窗口逐个打开外部单文件。
    Standalone,
}

impl Plinth {
    pub(super) fn active_external_file_open(&self) -> ExternalFileOpen {
        self.active_key()
            .and_then(|key| self.windows.iter().find(|s| s.key == key))
            .or_else(|| self.windows.first())
            .and_then(|slot| slot.app.config.external_file_open)
            .unwrap_or_default()
    }

    /// 已恢复的草稿可能是后台标签。重复打开同一路径时回到原文档，不以磁盘版本替换草稿。
    pub(super) fn window_with_document(&self, file: &std::path::Path) -> Option<WindowKey> {
        let path = plinth_editor::canonical_path(file);
        self.windows
            .iter()
            .find(|slot| !slot.app.window.hidden && slot.app.has_open_document(&path))
            .map(|slot| slot.key)
    }

    /// 仅依据已打开的文档和用户选定的窗口行为分配文件，不读取旧的目录注册表。
    pub(crate) fn external_open_plan(&self, targets: &[Target]) -> ExternalOpenPlan {
        if targets.is_empty() {
            return self.active_key().map_or(
                ExternalOpenPlan::NewWindow,
                ExternalOpenPlan::ExistingWindow,
            );
        }
        if targets.iter().any(|t| plinth_backend::fs::is_dir(&t.path)) {
            return ExternalOpenPlan::NewWindow;
        }

        let first = &targets[0].path;
        if let Some(key) = self.window_with_document(first) {
            return ExternalOpenPlan::ExistingWindow(key);
        }

        match self.active_external_file_open() {
            ExternalFileOpen::Standalone => ExternalOpenPlan::Standalone,
            ExternalFileOpen::NewTab => {
                let active = self.active_key();
                if let Some(key) = active
                    .and_then(|k| self.windows.iter().find(|s| s.key == k))
                    .filter(|s| !s.app.window.standalone_doc && !s.app.window.hidden)
                    .map(|s| s.key)
                    .or_else(|| {
                        self.windows
                            .iter()
                            .find(|s| !s.app.window.standalone_doc && !s.app.window.hidden)
                            .map(|s| s.key)
                    })
                {
                    return ExternalOpenPlan::ExistingWindow(key);
                }
                ExternalOpenPlan::NewWindow
            }
            ExternalFileOpen::NewWindow => ExternalOpenPlan::NewWindow,
        }
    }
    /// 在无侧栏、无标签栏、无状态栏的纯净独立窗口中打开单个文件；已打开同一文件的独立窗口直接聚焦。
    pub(super) fn open_standalone_file(
        &mut self,
        event_loop: &ActiveEventLoop,
        path: PathBuf,
    ) -> Option<WindowKey> {
        let path = plinth_config::files::canonicalize(&path).unwrap_or(path);
        if let Some(existing) = self.windows.iter().find(|slot| {
            slot.app.window.standalone_doc
                && !slot.app.window.hidden
                && slot
                    .app
                    .editor
                    .active()
                    .is_some_and(|doc| doc.path.as_deref() == Some(path.as_path()))
        }) {
            let key = existing.key;
            if let Some(app) = self.by_key(key) {
                app.raise();
            }
            self.active = Some(key);
            return Some(key);
        }

        let template = self.template.clone();
        let from = self.active_key().and_then(|key| {
            let slot = self.windows.iter().find(|s| s.key == key)?;
            Some((
                slot.app.config.clone(),
                slot.app.cascade_from(),
                slot.app.shared_glyphs(),
            ))
        });
        let (config, cascade, glyphs) = from.unwrap_or_default();
        let mut editor = Editor::default();
        editor.tab_width = config.tab_width.unwrap_or(editor.tab_width);
        let (key, proxy) = self.reserve();
        let mut app = App::new(editor, proxy, Bench::off(), config);
        app.init_standalone_doc();
        if let Some(t) = &template {
            app.store.config_path = t.config_path.clone();
            app.state = (t.state_path.as_deref())
                .map(State::load_from)
                .unwrap_or_default();
            app.store.state_path = t.state_path.clone();
            app.backup.root = t.backup_root.clone();
        }
        app.editor.diff_unified = app.config.diff_inline == Some(true);
        App::apply_preview_state(&mut app.editor, &app.state);
        // 第一个独立文档优先使用自己的位置，不能被工作区的层叠偏移覆盖。
        // 已有独立文档时仍错开窗口，避免看起来只打开了一篇。
        let previous = self
            .windows
            .iter()
            .rev()
            .find(|s| s.app.window.standalone_doc && !s.app.window.hidden);
        app.opening.cascade = match previous {
            Some(slot) => slot.app.cascade_from().or(cascade),
            None if app.saved_window_frame().and_then(|f| f.position).is_some() => None,
            None => cascade,
        };
        app.opening.glyphs_from = glyphs;
        self.add(key, app);
        self.active = Some(key);
        let app = self.by_key(key)?;
        app.open_path(&path);
        app.note_opened_file(&path);
        app.resumed(event_loop);
        let created = app.window_id().is_some();
        if created {
            app.raise();
        }
        self.refresh_shared();
        created.then_some(key)
    }
}

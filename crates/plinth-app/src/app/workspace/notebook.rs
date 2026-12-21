//! Navigation for the current local workspace.

use super::*;
use std::path::{Path, PathBuf};

const ROW: f32 = 30.0;
pub(crate) const FOOTER: f32 = 38.0;
pub(crate) const EXPLORER_BAR_H: f32 = 26.0;
/// 写作侧栏分组标题行的高度（逻辑像素）。
pub(crate) const SECTION_H: f32 = 26.0;
/// 写作侧栏置顶分组中每一行的高度（逻辑像素）。
pub(crate) const QUICK_ROW: f32 = 28.0;
/// 置顶分组最多列出的条目数（目录或笔记）。
const PINNED_LIMIT: usize = 8;

/// 写作侧栏中可以折叠的分组。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SidebarSection {
    Pinned,
    Docs,
}

impl SidebarSection {
    pub(crate) fn index(self) -> usize {
        match self {
            Self::Pinned => 0,
            Self::Docs => 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SidebarTarget {
    FilesTab,
    Search,
    NewNote,
    NewMenu,
    NewFolder,
    CollapseAll,
    TreeMenu,
    FolderMenu,
    ViewModeToggle,
    Settings,
    Background,
    FlatRow(usize),
    OpenTab(usize),
    OpenFolder,
    BrowseEntry(usize),
    ParentFolder,
    RefreshFolder,
    CloseTab(usize),
    FindFile,
    CloseFolder,
    PinnedItem(usize),
    Section(SidebarSection),
}

#[derive(Default)]
pub(crate) struct Navigation {
    pub(crate) files_tab: Rect,
    pub(crate) search: Rect,
    pub(crate) explorer_bar: Rect,
    pub(crate) new_note: Rect,
    pub(crate) new_menu: Rect,
    pub(crate) new_folder: Rect,
    pub(crate) collapse_all: Rect,
    pub(crate) tree_menu: Rect,
    pub(crate) folder_menu: Rect,
    pub(crate) view_mode: Rect,
    pub(crate) settings: Rect,
    pub(crate) footer: Rect,
    pub(crate) open_folder: Rect,
    pub(crate) parent_folder: Rect,
    pub(crate) refresh_folder: Rect,
    pub(crate) open_tabs: Vec<(Rect, usize)>,
    pub(crate) choose_folder: Rect,
    pub(crate) find_file: Rect,
    pub(crate) close_folder: Rect,
    pub(crate) document_count: usize,
    revealed: Option<(plinth_editor::DocumentId, usize, f32)>,
    pub(crate) sections: Vec<(Rect, SidebarSection)>,
    /// 置顶条目区域：`(行矩形, 归一化路径, 是否为目录)`。
    pub(crate) pinned_items: Vec<(Rect, PathBuf, bool)>,
}

impl Navigation {
    // Keep the close target clear of the scrollbar, including on narrow panels.
    pub(crate) fn close_button(row: Rect) -> Rect {
        Rect::new(row.right() - 33.0, row.y, 23.0, row.h).intersect(row)
    }

    /// 搜索与新建始终靠右并排，工作区名称使用剩余宽度。
    fn place_header(&mut self, side: Rect, floating: bool) {
        const INSET: f32 = 10.0;
        const BUTTON: f32 = 30.0;
        const CREATE_GAP: f32 = 6.0;
        const SEARCH_GAP: f32 = 4.0;
        let x = side.x + INSET;
        let y = if floating {
            side.y + INSET
        } else {
            (side.y + INSET).max(TOP_BAR_END + 2.0)
        };
        // 侧栏收起动画期间也保留三个互不重叠的命中区。
        let available = (side.w - INSET * 2.0 - SEARCH_GAP - CREATE_GAP).max(0.0);
        let button_w = BUTTON.min((available / 3.0).floor());
        let folder_w = available - button_w * 2.0;
        let search_x = x + folder_w + SEARCH_GAP;
        let create_x = search_x + button_w + CREATE_GAP;
        self.folder_menu = Rect::new(x, y, folder_w, BUTTON).intersect(side);
        self.search = Rect::new(search_x, y, button_w, BUTTON).intersect(side);
        self.new_menu = Rect::new(create_x, y, button_w, BUTTON).intersect(side);
    }
}

pub(crate) fn note_in(root: &Path, path: &Path) -> bool {
    path.strip_prefix(root).is_ok_and(|relative| {
        !relative.as_os_str().is_empty()
            && relative
                .components()
                .all(|part| !part.as_os_str().to_string_lossy().starts_with('.'))
            && plinth_preview::markdown::is_markdown(path)
    })
}

/// 把可能经 `canonicalize` 解析过的条目路径映射回工作区 `root` 下，便于匹配并保持树显示路径一致。
fn normalize_library_entry(root: &Path, canon_root: Option<&Path>, path: &Path) -> Option<PathBuf> {
    let valid_rel = |base: &Path| -> Option<PathBuf> {
        let rel = path.strip_prefix(base).ok()?;
        if rel.as_os_str().is_empty()
            || rel
                .components()
                .any(|part| part.as_os_str().to_string_lossy().starts_with('.'))
        {
            return None;
        }
        Some(root.join(rel))
    };
    valid_rel(root).or_else(|| canon_root.and_then(valid_rel))
}

impl App {
    /// Local writing windows use one document instead of a tab strip.
    pub(crate) fn writing_workspace(&self) -> bool {
        #[cfg(test)]
        if self.panels.sidebar.legacy_chrome {
            return false;
        }
        true
    }

    pub(crate) fn notebook_sidebar(&self) -> bool {
        self.writing_workspace() && !self.window.standalone_doc && self.editor.root().is_some()
    }

    /// 固定文件侧栏的绘制与点按共用同一块内收区域。浮层沿用原来的边界。
    pub(crate) fn sidebar_card(&self) -> Option<(Rect, f32)> {
        let layout = self.active_theme.layout;
        let (inset, radius) = match self.config.ui_sidebar_surface.unwrap_or_default() {
            plinth_config::SurfaceStyle::Flat => return None,
            plinth_config::SurfaceStyle::Card => {
                (crate::theme::CARD_MARGIN, crate::theme::RADIUS_ISLAND)
            }
            plinth_config::SurfaceStyle::Theme => (
                f32::from(layout.sidebar_inset?),
                f32::from(layout.sidebar_radius.unwrap_or(0)),
            ),
        };
        let side = self.layout.sidebar;
        if !self.notebook_sidebar()
            || self.panels.sidebar.peek
            || !(self.panels.sidebar.view == SidebarView::Files
                || (self.panels.sidebar.view == SidebarView::Search
                    && self.config.ui_sidebar_surface == Some(plinth_config::SurfaceStyle::Card)))
            || side.w <= 2.0 * inset
            || side.h <= 2.0 * inset
        {
            return None;
        }
        Some((side.inset(inset, inset), radius))
    }

    pub(crate) fn note_in_library(&self, path: &Path) -> bool {
        self.editor
            .workspace
            .as_ref()
            .is_some_and(|ws| ws.folders().any(|root| note_in(root, path)))
    }

    pub(crate) fn tree_depth_offset(&self) -> usize {
        0
    }

    pub(in crate::app) fn refresh_sidebar_entries(&mut self) {
        self.refresh_browser_filters();
        self.panels.tree.motion = None;
        self.relayout();
        self.clamp_tree_scroll();
        if let Some(row) = self.editor.workspace.as_ref().and_then(|ws| ws.selected) {
            self.scroll_tree_to(row, false);
        }
    }

    pub(crate) fn place_notebook_sidebar(&mut self) {
        let notebook = self.notebook_sidebar();
        let hidden = self.tree_hidden_entries();
        let (supported_only, excludes) = {
            let (s, e) = self.effective_file_filters();
            (s, e.to_vec())
        };
        if let Some(ws) = &mut self.editor.workspace {
            ws.set_hidden_entries(hidden);
            ws.set_reverse_name_order(notebook && self.panels.sidebar.reverse_name_order);
            ws.set_sort_by_modified(self.panels.sidebar.sort_by_modified);
            ws.set_sort_by_created(self.panels.sidebar.sort_by_created);
            ws.set_manual_sort(notebook && self.panels.sidebar.manual_sort);
            ws.set_supported_only(supported_only);
            ws.set_excludes(&excludes);
        }
        let revealed = self.panels.sidebar.navigation.revealed;
        self.panels.sidebar.navigation = Navigation::default();
        if !self.writing_workspace() {
            return;
        }

        let side = if self.document_sidebar() {
            if self.panels.sidebar.view == SidebarView::Outline {
                self.layout.tree = Rect::default();
                self.place_outline();
                return;
            }
            self.document_sidebar_body()
        } else {
            self.sidebar_card()
                .map_or(self.layout.sidebar, |(rect, _)| rect)
        };
        let pinned_items = self.sidebar_pinned_items();
        let collapsed = self.panels.sidebar.collapsed_sections;
        let empty_page = self.editor.tab_count() == 1 && self.pristine_document_tab();
        let nav = &mut self.panels.sidebar.navigation;

        match (notebook, self.panels.sidebar.view) {
            (true, SidebarView::Files | SidebarView::Search) => {
                nav.place_header(side, self.layout.sidebar.y > 0.5);

                let footer = Rect::new(
                    side.x,
                    (side.bottom() - FOOTER).max(side.y),
                    side.w,
                    FOOTER.min(side.h),
                )
                .intersect(side);
                nav.footer = footer;
                let settings_w = (footer.w - 12.0).max(0.0);
                let settings_h = 28.0_f32.min(footer.h);
                nav.settings = Rect::new(
                    footer.x + 6.0,
                    (footer.bottom() - 6.0 - settings_h).max(footer.y),
                    settings_w,
                    settings_h,
                )
                .intersect(side);

                nav.sections.clear();
                nav.pinned_items.clear();
                if self.panels.sidebar.view == SidebarView::Files {
                    let row_x = side.x + 8.0;
                    let row_w = (side.w - 16.0).max(0.0);
                    let mut y = nav.folder_menu.bottom();
                    if !pinned_items.is_empty() {
                        let head = Rect::new(row_x, y, row_w, SECTION_H).intersect(side);
                        nav.sections.push((head, SidebarSection::Pinned));
                        y += SECTION_H;
                        let pin_collapsed = collapsed[SidebarSection::Pinned.index()];
                        if !pin_collapsed {
                            for (path, is_dir) in pinned_items {
                                let row = Rect::new(row_x, y, row_w, QUICK_ROW).intersect(side);
                                nav.pinned_items.push((row, path, is_dir));
                                y += QUICK_ROW;
                            }
                        }
                        y += if pin_collapsed { 4.0 } else { 8.0 };
                    }

                    let exp = Rect::new(side.x, y, side.w, EXPLORER_BAR_H).intersect(side);
                    nav.explorer_bar = exp;
                    let flat = self.panels.sidebar.file_mode == super::SidebarFileMode::FlatList;
                    let btn = 22.0_f32;
                    let gap = 3.0_f32;
                    let btn_y = exp.y + (exp.h - btn) * 0.5;
                    let right_edge = (exp.right() - 10.0).max(exp.x);
                    let mut slots = Vec::with_capacity(4);
                    let count = if flat { 3usize } else { 4usize };
                    for idx in 0..count {
                        let x = right_edge
                            - (count - idx) as f32 * btn
                            - (count - 1 - idx) as f32 * gap;
                        slots.push(Rect::new(x, btn_y, btn, btn).intersect(exp));
                    }
                    nav.new_folder = slots[0];
                    nav.tree_menu = slots[1];
                    nav.view_mode = slots[2];
                    if !flat {
                        nav.collapse_all = slots[3];
                    }
                    let tree_top = exp.bottom() + 2.0;
                    let tree_h = if collapsed[SidebarSection::Docs.index()] {
                        0.0
                    } else {
                        (footer.y - 4.0 - tree_top).max(0.0)
                    };
                    self.layout.tree = Rect::new(side.x, tree_top, side.w, tree_h);
                }
            }
            (false, SidebarView::Files) => {
                if self.window.standalone_doc {
                    self.layout.tree.h = 0.0;
                    return;
                }
                let mut top = (side.y + 8.0).min(side.bottom());
                let mut bottom = side.bottom();
                if side.h >= ROW * 3.0 {
                    bottom -= ROW;
                    let button = ROW.min(side.w / 3.0);
                    nav.footer = Rect::new(side.x, bottom, side.w, ROW);
                    nav.new_note = Rect::new(side.x, bottom, button, ROW);
                    nav.find_file = Rect::new(side.right() - button, bottom, button, ROW);
                    nav.choose_folder =
                        Rect::new(side.x + button, bottom, side.w - 2.0 * button, ROW);
                }
                if let Some(folder) = &self.panels.sidebar.browser {
                    let button = ROW.min(side.w / 5.0);
                    let mut right = side.right();
                    let mut action = || {
                        right -= button;
                        Rect::new(right, top, button, ROW).intersect(side)
                    };
                    nav.close_folder = action();
                    nav.refresh_folder = action();
                    if folder.path.parent().is_some() {
                        nav.parent_folder = action();
                    }
                    nav.open_folder = Rect::new(side.x, top, right - side.x, ROW).intersect(side);
                    top = (top + ROW).min(bottom);
                    self.layout.tree = Rect::new(side.x, top, side.w, bottom - top);
                    return;
                }

                self.layout.tree = Rect::new(side.x, top, side.w, bottom - top);
                if empty_page {
                    self.panels.tree.scroll = 0.0;
                    return;
                }
                let tabs = self.editor.tabs();
                let documents = (0..tabs.len())
                    .filter(|&i| tabs[i].reading != Some(plinth_editor::Reading::NewTab));
                nav.document_count = documents.clone().count();
                // Reveal a changed selection once. Subsequent wheel events must be
                // able to move the active document outside the visible rows.
                if let Some(i) = self.editor.active
                    && let Some(position) = documents.clone().position(|index| index == i)
                {
                    nav.revealed = Some((tabs[i].id, position, self.layout.tree.h));
                    if nav.revealed != revealed {
                        let h = self.tree_row_height();
                        self.panels.tree.scroll = crate::layout::scroll_to_show(
                            self.panels.tree.scroll,
                            position as f32 * h,
                            (position + 1) as f32 * h,
                            self.layout.tree.h,
                        )
                        .max(0.0);
                    }
                }
                let rows = self.tree_rows();
                let visible = rows.visible();
                let nav = &mut self.panels.sidebar.navigation;
                for (slot, index) in visible.clone().zip(documents.skip(visible.start)) {
                    let (row, clip) = rows.row(slot);
                    let row = row.intersect(clip).intersect(self.layout.tree);
                    if row.h > 0.0 {
                        nav.open_tabs.push((row, index));
                    }
                }
            }
            _ => {}
        }
    }

    pub(crate) fn notebook_menu_open(&self, target: SidebarTarget) -> bool {
        use crate::app::input::context_menu::MenuTarget;
        let menu = self.overlays.context_menu.as_ref().map(|menu| &menu.target);
        matches!(
            (target, menu),
            (
                SidebarTarget::FolderMenu,
                Some(MenuTarget::NotebookWorkspaces { .. })
            ) | (SidebarTarget::TreeMenu, Some(MenuTarget::TreeTools))
                | (SidebarTarget::NewMenu, Some(MenuTarget::SidebarNew))
        )
    }

    /// 写作侧栏「置顶」分组要列出的条目（目录与文件，均在当前工作区或其附加目录内，路径归一化到对应根目录）。
    pub(crate) fn sidebar_pinned_items(&self) -> Vec<(PathBuf, bool)> {
        let Some(ws) = self.editor.workspace.as_ref() else {
            return Vec::new();
        };
        let folders: Vec<(PathBuf, Option<PathBuf>)> = ws
            .folders()
            .map(|root| {
                let canon = plinth_config::files::canonicalize(root).ok();
                (root.to_path_buf(), canon)
            })
            .collect();
        let mut pinned: Vec<(PathBuf, bool)> = Vec::new();
        for path in ws.pinned_notes() {
            let norm = folders
                .iter()
                .find_map(|(root, canon)| normalize_library_entry(root, canon.as_deref(), &path));
            if let Some(norm) = norm
                && !pinned.iter().any(|(existing, _)| existing == &norm)
                && let Ok(meta) = plinth_backend::fs::metadata(&norm)
            {
                if meta.is_dir() {
                    pinned.push((norm, true));
                } else if meta.is_file() {
                    pinned.push((norm, false));
                }
            }
        }
        pinned.sort_by(|(pa, da), (pb, db)| db.cmp(da).then_with(|| pa.cmp(pb)));
        pinned.truncate(PINNED_LIMIT);
        pinned
    }

    /// 返回侧栏「置顶」分组在 (`x`, `y`) 处的条目路径，供右键菜单使用。
    pub(crate) fn sidebar_pinned_item_at(&self, x: f32, y: f32) -> Option<PathBuf> {
        self.panels
            .sidebar
            .navigation
            .pinned_items
            .iter()
            .find_map(|(r, p, _)| r.contains(x, y).then(|| p.clone()))
    }

    /// 打开侧栏快捷行（置顶 / 最近）对应的笔记；双击在独立窗口中打开。
    pub(in crate::app) fn open_sidebar_note(&mut self, path: PathBuf, keep: bool) {
        if keep {
            self.link
                .shared
                .request(crate::plinth::Request::OpenStandaloneFile(path));
            return;
        }
        let already_active =
            self.editor.active().and_then(|d| d.path.as_deref()) == Some(path.as_path());
        if already_active {
            self.focus = Focus::Tree;
        } else {
            self.open_path(&path);
            self.focus = Focus::Editor;
        }
    }

    pub(crate) fn notebook_folder_heading(&self) -> Option<Rect> {
        if !self.sidebar_footer_present() {
            return None;
        }
        let rect = self.panels.sidebar.navigation.folder_menu;
        (rect.w > 0.0 && rect.h > 0.0).then_some(rect)
    }

    pub(in crate::app) fn open_notebook_workspaces(&mut self, at: (f32, f32)) {
        use crate::app::input::context_menu::MenuTarget;
        let Some(root) = self.editor.root() else {
            return;
        };
        let mut unique = Vec::new();
        for path in std::iter::once(root)
            .chain(self.workspaces.workspaces.iter().map(|w| w.path.as_path()))
            .chain(self.state.notebook_workspaces.iter().map(PathBuf::as_path))
        {
            let buf = path.to_path_buf();
            if !unique.contains(&buf) {
                unique.push(buf);
            }
        }
        let mut roots = Vec::with_capacity(unique.len());
        for path in &self.state.pinned_folders {
            if unique.contains(path) && !roots.contains(path) {
                roots.push(path.clone());
            }
        }
        for path in unique {
            if !roots.contains(&path) {
                roots.push(path);
            }
        }
        self.open_context_menu(MenuTarget::NotebookWorkspaces { roots }, at);
    }

    pub(crate) fn sidebar_flat_list(&self) -> bool {
        self.notebook_sidebar()
            && self.panels.sidebar.view == SidebarView::Files
            && self.panels.sidebar.file_mode == super::SidebarFileMode::FlatList
    }

    pub(crate) fn sidebar_footer_present(&self) -> bool {
        self.notebook_sidebar()
            && matches!(
                self.panels.sidebar.view,
                SidebarView::Files | SidebarView::Search
            )
            && (self.panels.sidebar.visible || self.panels.sidebar.peek)
    }

    pub(crate) fn sidebar_footer_opacity(&self) -> f32 {
        if self.sidebar_footer_present() {
            1.0
        } else {
            0.0
        }
    }

    pub(crate) fn sync_flat_notes(&mut self) {
        let Some(ws) = self.editor.workspace.as_ref() else {
            return;
        };
        let folders: Vec<PathBuf> = ws.folders().map(Path::to_path_buf).collect();
        let show_hidden = self.config.files_show_hidden == Some(true);
        let reverse = self.panels.sidebar.reverse_name_order;
        let pinned_notes = ws.pinned_notes();
        self.panels
            .sidebar
            .flat_notes
            .sync(&folders, show_hidden, reverse, &pinned_notes);
    }

    pub(in crate::app) fn invalidate_flat_notes(&mut self) {
        self.panels.sidebar.flat_notes.invalidate();
    }

    pub(crate) fn flat_notes_has_scrollbar(&self) -> bool {
        self.sidebar_flat_list() && self.flat_viewport().metrics().can_scroll()
    }

    pub(crate) fn flat_viewport(&self) -> crate::ui::ScrollViewport {
        let notes = &self.panels.sidebar.flat_notes;
        self.scroll_viewport(
            ScrollTarget::Tree,
            self.layout.tree,
            notes.content_height(),
            notes.scroll,
        )
    }

    pub(crate) fn flat_row_at(&self, y: f32) -> Option<usize> {
        self.flat_viewport().row_at(
            y,
            super::flat_list::FLAT_ROW,
            self.panels.sidebar.flat_notes.items.len(),
        )
    }

    pub(crate) fn clamp_flat_scroll(&mut self) {
        self.panels.sidebar.flat_notes.scroll = self.flat_viewport().metrics().offset;
    }

    /// Keep the tree viewport fixed while revealing the footer near the bottom.
    pub(crate) fn document_footer_visible(&self) -> bool {
        let footer = self.panels.sidebar.navigation.footer;
        if !self.document_sidebar() || footer.h <= 0.0 {
            return false;
        }
        let (x, y) = self.pointer.mouse;
        self.pointer.modality == crate::ui::InputModality::Touch
            || (self.pointer.cursor_inside
                && self.layout.sidebar.contains(x, y)
                && y >= footer.y - 48.0)
    }

    pub(in crate::app) fn notebook_sidebar_at(&self, x: f32, y: f32) -> Option<SidebarTarget> {
        let nav = &self.panels.sidebar.navigation;
        if self.document_sidebar() && nav.footer.contains(x, y) && !self.document_footer_visible() {
            return Some(SidebarTarget::Background);
        }
        if !nav.open_tabs.is_empty()
            && self.layout.tree.contains(x, y)
            && x >= self.layout.tree.right() - crate::theme::SCROLLBAR_HIT
            && self.tree_rows().view.metrics().can_scroll()
        {
            return None;
        }
        if self.sidebar_footer_present() {
            if nav.settings.contains(x, y) {
                return Some(SidebarTarget::Settings);
            }
            if nav.folder_menu.contains(x, y) {
                return Some(SidebarTarget::FolderMenu);
            }
            if nav.new_menu.contains(x, y) {
                return Some(SidebarTarget::NewMenu);
            }
            if nav.footer.contains(x, y) {
                return Some(SidebarTarget::Background);
            }
        }
        [
            (nav.files_tab, SidebarTarget::FilesTab),
            (nav.search, SidebarTarget::Search),
            (nav.new_note, SidebarTarget::NewNote),
            (nav.new_folder, SidebarTarget::NewFolder),
            (nav.view_mode, SidebarTarget::ViewModeToggle),
            (nav.tree_menu, SidebarTarget::TreeMenu),
            (nav.collapse_all, SidebarTarget::CollapseAll),
            (nav.choose_folder, SidebarTarget::OpenFolder),
            (nav.find_file, SidebarTarget::FindFile),
            (nav.close_folder, SidebarTarget::CloseFolder),
            (nav.open_folder, SidebarTarget::OpenFolder),
            (nav.parent_folder, SidebarTarget::ParentFolder),
            (nav.refresh_folder, SidebarTarget::RefreshFolder),
        ]
        .into_iter()
        .chain(nav.open_tabs.iter().flat_map(|&(r, i)| {
            [
                (Navigation::close_button(r), SidebarTarget::CloseTab(i)),
                (r, SidebarTarget::OpenTab(i)),
            ]
        }))
        .chain(
            nav.pinned_items
                .iter()
                .enumerate()
                .map(|(i, (r, _, _))| (*r, SidebarTarget::PinnedItem(i))),
        )
        .chain(
            nav.sections
                .iter()
                .map(|&(r, s)| (r, SidebarTarget::Section(s))),
        )
        .chain(std::iter::once((
            nav.explorer_bar,
            SidebarTarget::Section(SidebarSection::Docs),
        )))
        .find_map(|(rect, target)| rect.contains(x, y).then_some(target))
        .or_else(|| {
            if self.document_sidebar()
                && self.panels.sidebar.view == SidebarView::Files
                && let Some(folder) = &self.panels.sidebar.browser
                && self.layout.tree.contains(x, y)
            {
                let rows = self.tree_rows();
                if rows.view.metrics().can_scroll()
                    && x >= self.layout.tree.right() - crate::theme::SCROLLBAR_HIT
                {
                    return None;
                }
                return rows
                    .view
                    .row_at(y, rows.height, folder.entries.len())
                    .map(SidebarTarget::BrowseEntry);
            }
            if self.sidebar_flat_list() {
                let tree = self.layout.tree;
                if tree.contains(x, y)
                    && !(self.flat_notes_has_scrollbar()
                        && x >= tree.right() - crate::theme::SCROLLBAR_HIT)
                {
                    return Some(
                        self.flat_row_at(y)
                            .map_or(SidebarTarget::Background, SidebarTarget::FlatRow),
                    );
                }
            }
            // 没有文件夹或「文档」已折叠时，文件树高度为零，空白仍可点击。
            let tree = self.layout.tree;
            (self.writing_workspace()
                && !self.window.standalone_doc
                && self.panels.sidebar.view == SidebarView::Files
                && tree.h == 0.0
                && y >= tree.y
                && self.layout.sidebar.contains(x, y))
            .then_some(SidebarTarget::Background)
        })
    }

    pub(in crate::app) fn press_notebook_sidebar(&mut self, target: SidebarTarget) {
        use crate::app::input::context_menu::{MenuTarget, menu_below};
        match target {
            SidebarTarget::FilesTab => {
                if self.panels.sidebar.view != SidebarView::Files {
                    self.show_files();
                }
            }
            SidebarTarget::Search => {
                if self.notebook_sidebar() {
                    self.open_picker();
                } else if self.panels.sidebar.view == SidebarView::Search {
                    self.show_files();
                } else {
                    self.focus_global_search(false, None);
                }
            }
            SidebarTarget::NewNote => self.new_file(),
            SidebarTarget::NewFolder => self.start_new_entry(true),
            SidebarTarget::CollapseAll => {
                self.toggle_tree_expand_all();
            }
            SidebarTarget::FolderMenu => {
                let menu = self.panels.sidebar.navigation.folder_menu;
                self.open_notebook_workspaces((menu.x, menu.bottom() + 4.0));
            }
            SidebarTarget::ViewModeToggle => {
                use super::SidebarFileMode::{FlatList, Tree};
                self.panels.sidebar.file_mode = match self.panels.sidebar.file_mode {
                    Tree => FlatList,
                    FlatList => Tree,
                };
                if self.panels.sidebar.view != SidebarView::Files {
                    self.set_sidebar_view(SidebarView::Files);
                }
                self.remember_sidebar_outline(false);
                if self.panels.sidebar.file_mode == FlatList {
                    self.sync_flat_notes();
                    self.clamp_flat_scroll();
                }
                self.relayout();
                self.request_redraw();
            }
            SidebarTarget::Settings => {
                let _ = self.run_action(crate::keymap::Action::Settings);
            }
            SidebarTarget::Background => {
                if self.notebook_sidebar()
                    && !self.command_held()
                    && !self.pointer.modifiers.shift_key()
                {
                    self.return_to_new_tab();
                }
            }
            SidebarTarget::FlatRow(index) => {
                let Some(path) = self
                    .panels
                    .sidebar
                    .flat_notes
                    .items
                    .get(index)
                    .map(|item| item.path.clone())
                else {
                    return;
                };
                let (x, y) = self.pointer.mouse;
                let keep = self.click_count(x, y) == 2;
                self.panels.tree.drag =
                    Some(super::tree_drag::TreeDrag::from_note(path, (x, y), keep));
            }
            SidebarTarget::TreeMenu => {
                let menu = self.panels.sidebar.navigation.tree_menu;
                self.open_context_menu(MenuTarget::TreeTools, menu_below(menu));
            }
            SidebarTarget::OpenTab(index) => self.activate_tab(index),
            SidebarTarget::OpenFolder => self.pick(Pick::OpenFolder),
            SidebarTarget::BrowseEntry(i) => self.open_browser_entry(i),
            SidebarTarget::RefreshFolder => self.refresh_browser_filters(),
            SidebarTarget::ParentFolder => {
                if let Some(parent) = self
                    .panels
                    .sidebar
                    .browser
                    .as_ref()
                    .and_then(|folder| folder.path.parent())
                {
                    self.browse_folder(parent.to_owned());
                }
            }
            SidebarTarget::CloseTab(index) => self.close_tab(index),
            SidebarTarget::FindFile => self.open_picker(),
            SidebarTarget::CloseFolder => {
                self.panels.sidebar.browser = None;
                self.panels.tree.scroll = 0.0;
                self.focus = Focus::Editor;
                self.relayout();
            }
            SidebarTarget::NewMenu => {
                let button = self.panels.sidebar.navigation.new_menu;
                self.open_context_menu(MenuTarget::SidebarNew, menu_below(button));
            }
            SidebarTarget::PinnedItem(i) => {
                let Some((path, is_dir)) = self
                    .panels
                    .sidebar
                    .navigation
                    .pinned_items
                    .get(i)
                    .map(|(_, p, d)| (p.clone(), *d))
                else {
                    return;
                };
                if !is_dir {
                    let (x, y) = self.pointer.mouse;
                    let keep = self.click_count(x, y) == 2;
                    self.panels.tree.drag =
                        Some(super::tree_drag::TreeDrag::from_note(path, (x, y), keep));
                    return;
                }
                if self.click_count(self.pointer.mouse.0, self.pointer.mouse.1) == 2 {
                    self.open_in_new_window(&path);
                    return;
                }
                self.panels.sidebar.collapsed_sections[SidebarSection::Docs.index()] = false;
                if self.panels.sidebar.file_mode == super::SidebarFileMode::FlatList {
                    self.panels.sidebar.file_mode = super::SidebarFileMode::Tree;
                }
                let was_selected = self
                    .editor
                    .workspace
                    .as_ref()
                    .and_then(|ws| ws.selected_entry())
                    .is_some_and(|e| e.path == path);
                if let Some(ws) = &mut self.editor.workspace {
                    ws.reveal(&path);
                }
                if let Some(row) = self
                    .editor
                    .workspace
                    .as_ref()
                    .and_then(|ws| ws.row_of(&path))
                {
                    if was_selected {
                        self.set_dir_expanded(row, None);
                    } else if !self.editor.workspace.as_ref().unwrap().rows()[row].expanded {
                        self.set_dir_expanded(row, Some(true));
                    }
                    self.relayout();
                    self.scroll_tree_to(row, true);
                } else {
                    self.relayout();
                }
                self.focus = Focus::Tree;
                self.request_redraw();
            }
            SidebarTarget::Section(section) => {
                let slot = &mut self.panels.sidebar.collapsed_sections[section.index()];
                *slot = !*slot;
                self.relayout();
                self.request_redraw();
            }
        }
    }

    pub(super) fn note_edit_saved(&mut self, id: DocumentId, edited: bool) {
        if !edited {
            return;
        }
        if let Some(path) = self.editor.document(id).and_then(|doc| doc.path.clone()) {
            self.invalidate_flat_notes();
            if self.note_in_library(&path) {
                self.note_links_changed(false, std::slice::from_ref(&path));
                self.notebook_search_changed(false, std::slice::from_ref(&path));
            }
        }
    }
}

#[test]
fn header_keeps_search_between_workspace_and_create_at_every_width() {
    for floating in [false, true] {
        for width in [250.0, 155.0, 100.0, 80.0] {
            let side = Rect::new(8.0, 8.0, width, 600.0);
            let mut nav = Navigation::default();
            nav.place_header(side, floating);
            assert!(nav.folder_menu.w > 0.0);
            assert_eq!(nav.folder_menu.y, nav.search.y);
            assert_eq!(nav.search.y, nav.new_menu.y);
            assert!(nav.search.x >= nav.folder_menu.right());
            assert!(nav.search.w > 0.0 && nav.search.w == nav.new_menu.w);
            assert!(nav.search.right() <= nav.new_menu.x);
            assert!(nav.new_menu.right() <= side.right());
        }
    }
}

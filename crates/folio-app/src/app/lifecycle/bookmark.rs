//! 单行书签。先量本地化菜单，再给文档标签分配剩余宽度。
//! 标签绘制、窗口拖动和菜单输入共同使用这里算出的矩形。

use super::*;
use crate::app::desktop_menu::spec::MenuSection;
use crate::app::workspace::doc_chrome::{DOC_ACTIONS_H, DOC_ACTIONS_W};

const DRAG_SPACE: f32 = 64.0;
const MENU_GAP: f32 = 16.0;
// 保留一篇可辨认的文稿、新建和列表。文件名再长也不改变标题栏的高度。
const MIN_TABS: f32 = 100.0 + 2.0 * BUTTON + 8.0;
const HISTORY_W: f32 = 26.0 + BUTTON_SMALL;

/// 在展开按钮动画前按其最终宽度判断，避免过渡期间挤掉文档标题与关闭按钮。
pub(super) fn fits_tool(layout: &Layout, width: f32) -> bool {
    layout.bookmark_strip.w == 0.0 || layout.tabs.w >= width + TAB_GAP + MIN_TABS
}

impl App {
    pub(crate) fn bookmark_bar(&self) -> bool {
        self.writing_workspace()
            && self.effective_tab_style() == folio_config::TabStyle::Bookmark
            && self.tab_strip_shown()
    }

    pub(super) fn bookmark_height(&self) -> f32 {
        // macOS 的原生红绿灯与原有 40 px 标题区垂直居中。
        let base = if self.window.app_menu { 46.0 } else { TOP_BAR };
        base.max((self.fonts.ui + 20.0).ceil())
    }

    pub(super) fn place_bookmark_bar(&mut self) {
        let height = self.bookmark_height();
        let menu = self.window.app_menu && self.menu_bar_enabled();
        let split = self.editor.panes.is_split();
        let toggle = self.sidebar_button_shown();
        let compact = self.window.app_menu && self.app_menu_button_shown();
        let lights = if self.window.app_menu {
            0.0
        } else {
            crate::layout::traffic_lights_end()
        };
        if menu && let Some(renderer) = self.frame.renderer.as_ref() {
            self.layout.menu_widths = MenuSection::ALL.map(|section| {
                renderer
                    .measure(folio_render::FontKind::Ui, self.fonts.ui, section.title())
                    .ceil()
            });
        }
        let text_width = self.layout.menu_widths.iter().sum::<f32>();
        let l = &mut self.layout;
        let w = l.window.w;
        let y = (height - BUTTON) * 0.5;
        let right = if l.controls.w > 0.0 { l.controls.x } else { w };
        let drag = if l.controls.w > 0.0 || lights > 0.0 {
            DRAG_SPACE
        } else {
            0.0
        };
        let end = (right - drag - 8.0).max(0.0);
        let mut left = if lights > 0.0 { lights + 14.0 } else { 8.0 };
        let count = MenuSection::ALL.len() as f32;
        let menu_left = 34.0;
        let side_tools = l.sidebar.right() >= 128.0 && !split;
        let toggle_space = if toggle && !side_tools {
            SIDEBAR_TRIGGER_W + SIDEBAR_TRIGGER_GAP + MENU_GAP
        } else {
            0.0
        };
        let room = end - menu_left - toggle_space;
        let full_menu = menu && room >= text_width + 6.0 * count;
        if full_menu {
            let padding = ((room - text_width) / count).floor().min(14.0);
            l.menu_bar = Rect::new(menu_left, 0.0, text_width + count * padding, height);
            left = l.menu_bar.right() + MENU_GAP;
        } else if menu || compact {
            // 极窄窗口保留原字号，菜单暂存到主菜单按钮，用户设置保持不变。
            l.app_menu_button = Rect::new(left, y, BUTTON, BUTTON);
            left += BUTTON + BUTTON_GAP;
        }

        let side_tools = full_menu && side_tools;
        if !side_tools {
            if toggle {
                l.sidebar_button = Rect::new(left, y, SIDEBAR_TRIGGER_W, BUTTON);
                left += SIDEBAR_TRIGGER_W + SIDEBAR_TRIGGER_GAP;
            } else {
                l.sidebar_button = Rect::default();
            }
            if !full_menu && end - left >= HISTORY_W + MIN_TABS + 80.0 {
                l.history_bar = Rect::new(left, 0.0, HISTORY_W, height);
                left += HISTORY_W + MENU_GAP;
            }
        }

        // 分屏各有独立的标签栏。跨窗菜单不占用左侧窗格的可滚动区域。
        let minimum = if full_menu {
            MIN_TABS + DOC_ACTIONS_W + BUTTON + 8.0
        } else {
            // 无文字菜单时紧凑标题区也能保留新建、列表和当前文档。
            2.0 * BUTTON + 60.0
        };
        let wrap = split || end - left < minimum;
        let (top, row_h, start, limit) = if wrap {
            (
                height,
                TOP_BAR,
                if split { l.editor.x } else { 8.0 },
                w - 8.0,
            )
        } else {
            (0.0, height, left, end)
        };
        let bottom = top + row_h;
        l.bookmark_strip = Rect::new(0.0, 0.0, w, bottom);
        l.top_bar = Rect::new(0.0, top, w, row_h);
        l.tabs = Rect::new(start, top, (limit - start).max(0.0), row_h);

        let side_y = if side_tools {
            let tools = Rect::new(0.0, bottom, l.sidebar.right(), 36.0);
            l.sidebar_button = if toggle {
                Rect::new(12.0, bottom + 4.0, SIDEBAR_TRIGGER_W, BUTTON)
            } else {
                Rect::default()
            };
            l.history_bar = Rect::new(tools.right() - HISTORY_W - 12.0, bottom, HISTORY_W, tools.h);
            tools.bottom()
        } else {
            bottom
        };
        let shift = bottom - l.editor.y;
        for rect in [&mut l.editor, &mut l.gutter, &mut l.text, &mut l.card] {
            if rect.w > 0.0 {
                rect.h = (rect.bottom() - bottom).max(0.0);
                rect.y = bottom;
            }
        }
        for rect in [&mut l.sidebar, &mut l.splitter] {
            rect.h = (rect.bottom() - side_y).max(0.0);
            rect.y = side_y;
        }
        l.sidebar_header.y = side_y;
        l.tree.h = (l.tree.bottom() - l.sidebar_header.bottom()).max(0.0);
        l.tree.y = l.sidebar_header.bottom();
        for rect in [&mut l.search, &mut l.picker] {
            if rect.h > 0.0 {
                rect.y += shift;
            }
        }
    }

    /// 标签与新建按钮根据实际排版落位。重排时沿用最后一帧命中位置，
    /// 本帧测完标题后再同步一次；预留宽度始终按固定右端计算，避免循环依赖。
    pub(crate) fn align_bookmark_actions(&mut self) {
        let l = &mut self.layout;
        if l.doc_actions.w > 0.0
            && !self.editor.panes.is_split()
            && let Some(list) = self.tabs.list
            && list.y == l.doc_actions.y
            && list.x >= l.tabs.x
            && list.right() <= l.tabs.right() + 0.01
        {
            l.doc_actions.x = list.right() + BUTTON_GAP;
        }
    }

    /// 插件按钮只使用剩余空间，优先保证文档菜单、新建和列表可达。
    pub(super) fn place_bookmark_actions(&mut self) {
        let tabs = self.layout.tabs;
        if tabs.w < DOC_ACTIONS_W + 2.0 * BUTTON + 64.0 + BUTTON_GAP {
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        if !self.extensions.items.is_empty() {
            let room = (tabs.w - MIN_TABS - BUTTON_GAP - DOC_ACTIONS_W).max(0.0);
            let limit = ((room / DOC_ACTIONS_W) as usize).min(6);
            if limit > 0 {
                self.extensions.toolbar = self.plugin_toolbar(limit);
            }
        }
        let w = DOC_ACTIONS_W * (self.extensions.toolbar.len() + 1) as f32;
        let y = tabs.y + (tabs.h - DOC_ACTIONS_H) * 0.5;
        self.layout.doc_actions = Rect::new(tabs.right() - w, y, w, DOC_ACTIONS_H);
        self.layout.tabs.w -= w + BUTTON_GAP;
        self.align_bookmark_actions();
    }
}

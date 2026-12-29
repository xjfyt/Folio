//! 应用自己绘制的标题栏（macOS 以外的平台，配置 `ui.titleBarStyle` 不是 `native` 时）：窗口
//! 不要系统的边框和标题栏，顶栏右端放最小化、最大化（还原）、关闭三个按钮，顶栏空白处仍然可以
//! 拖动窗口、双击最大化；窗口没有最大化时，四边和四角各留一条细边，按下拖动改变窗口大小。

use winit::window::ResizeDirection;

use super::*;

/// 顶栏右端的一个窗口按钮。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowControl {
    /// 最小化。
    Minimize,
    /// 最大化；已经最大化时还原。
    Maximize,
    /// 关闭窗口。
    Close,
}

impl WindowControl {
    /// 从左到右的顺序。
    pub const ALL: [WindowControl; 3] = [
        WindowControl::Minimize,
        WindowControl::Maximize,
        WindowControl::Close,
    ];
}

/// 窗口按钮一组的宽度（逻辑像素）：三个按钮，彼此相隔 `BUTTON_GAP`。
pub(crate) const WINDOW_CONTROLS_W: f32 = 3.0 * BUTTON + 2.0 * BUTTON_GAP;

/// Windows 文稿窗口采用系统标题栏的逻辑尺寸，三个按钮首尾相接。
const DOCUMENT_TITLE_HEIGHT: f32 = 32.0;
const CAPTION_BUTTON_WIDTH: f32 = 46.0;

/// 窗口边缘可以拖动改变大小的宽度（逻辑像素）。
pub(in crate::app) const RESIZE_EDGE: f32 = 4.0;

/// 改变窗口大小的方向对应的鼠标指针。
pub(crate) fn resize_cursor(direction: ResizeDirection) -> CursorIcon {
    match direction {
        ResizeDirection::North => CursorIcon::NResize,
        ResizeDirection::South => CursorIcon::SResize,
        ResizeDirection::East => CursorIcon::EResize,
        ResizeDirection::West => CursorIcon::WResize,
        ResizeDirection::NorthEast => CursorIcon::NeResize,
        ResizeDirection::NorthWest => CursorIcon::NwResize,
        ResizeDirection::SouthEast => CursorIcon::SeResize,
        ResizeDirection::SouthWest => CursorIcon::SwResize,
    }
}

impl App {
    /// 普通文件窗口仅在没有标签栏时使用简洁标题，避免覆盖多文档的标签。
    pub(crate) fn document_title_bar(&self) -> bool {
        cfg!(windows)
            && self.window.controls
            && self.window.app_menu
            && self.document_sidebar()
            && !self.editor.panes.is_split()
            && !self.tab_strip_shown()
    }

    pub(super) fn place_document_title(&mut self) {
        let l = &mut self.layout;
        l.top_bar = Rect::new(0.0, 0.0, l.window.w, DOCUMENT_TITLE_HEIGHT);
        l.tabs = Rect::default();
        l.sidebar_button = Rect::default();
        if l.app_menu_button.w > 0.0 {
            l.app_menu_button.x = 4.0;
            l.app_menu_button.y = (DOCUMENT_TITLE_HEIGHT - l.app_menu_button.h) / 2.0;
        }
    }

    /// 原生窗口过程和应用内鼠标命中必须使用相同边界，避免拖动区域盖住菜单。
    pub(crate) fn caption_height(&self) -> f32 {
        if self.bookmark_bar() {
            self.bookmark_height()
        } else if self.document_title_bar() {
            DOCUMENT_TITLE_HEIGHT
        } else {
            TOP_BAR_END
        }
    }

    /// 按配置决定是否由应用绘制标题栏，并相应地打开或关闭系统的边框和标题栏。
    pub(in crate::app) fn sync_title_bar(&mut self) {
        self.window.controls = !self.settings.standalone
            && !cfg!(any(target_os = "macos", target_arch = "wasm32"))
            && self.config.ui_native_title_bar != Some(true);
        self.window.app_menu =
            !self.settings.standalone && !cfg!(any(target_os = "macos", target_arch = "wasm32"));
        if let Some(window) = &self.window.handle {
            window.set_decorations(!self.window.controls);
        }
        self.sync_window_corners();
    }

    /// 在顶栏右端放置窗口按钮，标签栏让出这一块；终端面板在右边时它的标签栏也让出。
    ///
    /// 不由应用绘制标题栏时为空矩形。
    pub(in crate::app) fn place_window_controls(&mut self) {
        let document = self.document_title_bar();
        let bookmark = self.bookmark_bar();
        let bookmark_height = self.bookmark_height();
        let writing = self.writing_workspace();
        let l = &mut self.layout;
        l.controls = Rect::default();
        if !self.window.controls {
            return;
        }
        if bookmark {
            let width = (3.0 * CAPTION_BUTTON_WIDTH).min(l.window.w * 0.5);
            l.controls = Rect::new(l.window.right() - width, 0.0, width, bookmark_height);
            return;
        }
        if document {
            let width = 3.0 * CAPTION_BUTTON_WIDTH;
            l.controls = Rect::new(l.window.right() - width, 0.0, width, DOCUMENT_TITLE_HEIGHT);
            return;
        }
        let top = ISLAND_MARGIN + (TOP_BAR - BUTTON) / 2.0;
        let right = if l.card.w > 0.0 && l.card.right() < l.window.right() {
            l.card.right()
        } else {
            l.window.right() - ISLAND_MARGIN - 6.0
        };
        l.controls = Rect::new(right - WINDOW_CONTROLS_W, top, WINDOW_CONTROLS_W, BUTTON);
        let gap = if writing { 12.0 } else { TAB_GAP };
        let end = l.controls.x - gap;
        if l.tabs.right() > end {
            l.tabs.w = (end - l.tabs.x).max(0.0);
        }
    }

    /// 每个窗口按钮的位置。
    pub(crate) fn window_control_rects(&self) -> [(Rect, WindowControl); 3] {
        let c = self.layout.controls;
        let (width, step) = if self.bookmark_bar() {
            (c.w / 3.0, c.w / 3.0)
        } else if self.document_title_bar() {
            (CAPTION_BUTTON_WIDTH, CAPTION_BUTTON_WIDTH)
        } else {
            (BUTTON, BUTTON + BUTTON_GAP)
        };
        std::array::from_fn(|i| {
            let x = c.x + i as f32 * step;
            (Rect::new(x, c.y, width, c.h), WindowControl::ALL[i])
        })
    }

    /// `(x, y)` 处的窗口按钮。
    pub(in crate::app) fn window_control_at(&self, x: f32, y: f32) -> Option<WindowControl> {
        if !self.layout.controls.contains(x, y) {
            return None;
        }
        crate::layout::hit(&self.window_control_rects(), x, y)
    }

    /// `(x, y)` 处可以拖动改变窗口大小的方向：只在应用绘制标题栏、窗口没有最大化时有。
    pub(in crate::app) fn resize_edge_at(&self, x: f32, y: f32) -> Option<ResizeDirection> {
        if !self.window.controls
            || self
                .window
                .handle
                .as_ref()
                .is_some_and(|w| w.is_maximized())
        {
            return None;
        }
        let w = self.layout.window;
        let corner_radius = self.window.corner_radii[0];
        if corner_radius > 0.5 {
            let corner = RESIZE_EDGE.max((corner_radius * 0.65 / self.zoom()).min(8.0));
            let (left, right) = (x < corner, x >= w.right() - corner);
            let (top, bottom) = (y < corner, y >= w.bottom() - corner);
            match (top, bottom, left, right) {
                (true, _, true, _) => return Some(ResizeDirection::NorthWest),
                (true, _, _, true) => return Some(ResizeDirection::NorthEast),
                (_, true, true, _) => return Some(ResizeDirection::SouthWest),
                (_, true, _, true) => return Some(ResizeDirection::SouthEast),
                _ => {}
            }
        }
        let (left, right) = (x < RESIZE_EDGE, x >= w.right() - RESIZE_EDGE);
        let (top, bottom) = (y < RESIZE_EDGE, y >= w.bottom() - RESIZE_EDGE);
        Some(match (top, bottom, left, right) {
            (true, _, true, _) => ResizeDirection::NorthWest,
            (true, _, _, true) => ResizeDirection::NorthEast,
            (_, true, true, _) => ResizeDirection::SouthWest,
            (_, true, _, true) => ResizeDirection::SouthEast,
            (true, ..) => ResizeDirection::North,
            (_, true, ..) => ResizeDirection::South,
            (_, _, true, _) => ResizeDirection::West,
            (_, _, _, true) => ResizeDirection::East,
            _ => return None,
        })
    }

    /// 按下窗口边缘：交给系统拖动改变窗口大小。
    pub(in crate::app) fn start_resize(&self, direction: ResizeDirection) {
        if let Some(window) = &self.window.handle {
            let _ = window.drag_resize_window(direction);
        }
    }

    /// 点击窗口按钮。
    pub(in crate::app) fn press_window_control(&mut self, control: WindowControl) {
        match control {
            WindowControl::Minimize => {
                if let Some(window) = &self.window.handle {
                    window.set_minimized(true);
                }
            }
            WindowControl::Maximize => self.toggle_maximized(),
            WindowControl::Close => self.request_close_window(),
        }
    }

    /// 窗口是否最大化（没有窗口时为否）。
    pub(crate) fn window_maximized(&self) -> bool {
        self.window
            .handle
            .as_ref()
            .is_some_and(|w| w.is_maximized())
    }

    /// 切换窗口的最大化。
    pub(in crate::app) fn toggle_maximized(&self) {
        if let Some(window) = &self.window.handle {
            window.set_maximized(!window.is_maximized());
        }
    }
}

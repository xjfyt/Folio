//! 平铺菜单的标题宽度、交互底色与键盘入口。

use super::*;
use crate::app::desktop_menu::spec::MenuSection;
use crate::app::input::keyboard::KeyPress;
use folio_render::FontKind;
use winit::event::ElementState;
use winit::keyboard::{Key, KeyCode, KeyLocation, ModifiersState, PhysicalKey};

#[test]
fn menu_titles_use_only_the_localized_text_and_keep_alt_shortcuts() {
    let mut app = blank_app(false);
    app.window.app_menu = true;
    paint(&mut app);
    let sections = app.hits.menu_sections.clone();
    assert_eq!(sections.len(), MenuSection::ALL.len());
    let renderer = app.frame.renderer.as_ref().unwrap();
    for &(rect, section) in &sections {
        let title = renderer.measure(FontKind::Ui, app.fonts.ui, section.title());
        assert_eq!(rect.w, title.ceil() + 20.0);
        assert_eq!(rect.h, app.layout.menu_bar.h);
    }

    app.pointer.modifiers = ModifiersState::ALT;
    for (section, (base, code)) in MenuSection::ALL.into_iter().zip([
        ("f", KeyCode::KeyF),
        ("e", KeyCode::KeyE),
        ("p", KeyCode::KeyP),
        ("o", KeyCode::KeyO),
        ("v", KeyCode::KeyV),
        ("t", KeyCode::KeyT),
        ("h", KeyCode::KeyH),
    ]) {
        let key = KeyPress {
            state: ElementState::Pressed,
            logical_key: Key::Character(base.into()),
            physical_key: PhysicalKey::Code(code),
            location: KeyLocation::Standard,
            text: None,
            repeat: false,
        };
        app.on_key_press(&key, base, None);
        assert_eq!(
            app.overlays.menu_button,
            Some(MenuButton::MenuSection(section))
        );
    }
    paint(&mut app);
    assert_eq!(app.hits.menu_sections, sections);
}

#[test]
fn menu_hover_is_inset_but_the_whole_row_is_clickable_in_both_themes() {
    for dark in [false, true] {
        let mut app = blank_app(dark);
        app.window.app_menu = true;
        app.window.controls = true;
        paint(&mut app);
        let (rect, section) = app.hits.menu_sections[0];
        let x = rect.x + 5.0;
        let pixel = |app: &App, y: f32| {
            let renderer = app.frame.renderer.as_ref().unwrap();
            let scale = renderer.scale_factor();
            let image = renderer.image().unwrap();
            image.pixels[(y * scale) as usize * image.width as usize + (x * scale) as usize]
        };
        let edge = rect.y + 1.0;
        let middle = rect.y + rect.h * 0.5;
        let background = pixel(&app, middle);
        app.on_mouse_move(x, edge);
        paint(&mut app);
        assert_eq!(app.pointer.hover, Hover::MenuSection(section));
        assert_eq!(pixel(&app, edge), background);
        assert_ne!(pixel(&app, middle), background);
        app.on_mouse_down(MouseButton::Left);
        app.on_mouse_up(MouseButton::Left);
        assert_eq!(
            app.overlays.menu_button,
            Some(MenuButton::MenuSection(section))
        );
    }
}

#[test]
fn bookmark_bar_keeps_menu_tabs_and_caption_on_one_row() {
    let mut app = blank_app(false);
    app.panels.sidebar.legacy_chrome = false;
    app.window.app_menu = true;
    app.window.controls = true;
    app.frame.renderer =
        Some(Renderer::offscreen(1280.0, 680.0, SCALE, app.palette.frame_bg, None, None).unwrap());
    // 文稿模式的加号会复用空白页。用两篇有内容的草稿检查新建和切换。
    app.new_file_with_text("# First draft");
    app.new_file_with_text("# Second draft");
    shoot(&mut app, "bookmark-wide");
    let l = app.layout;
    assert_eq!(l.menu_bar.y, l.tabs.y);
    assert!(l.menu_bar.right() <= l.tabs.x);
    assert_eq!(l.view_header.h, 0.0);
    assert_eq!(l.editor.y, l.tabs.bottom());
    assert_eq!(app.hits.tabs.len(), 2);
    assert_eq!(app.hits.menu_sections.len(), MenuSection::ALL.len());
    for (r, section) in app.hits.menu_sections.clone() {
        let (x, y) = (r.x + 0.5 * r.w, r.y + 0.5 * r.h);
        assert!(app.caption_controls().iter().any(|c| c.contains(x, y)));
        assert!(!app.over_title_bar(x, y));
        app.on_mouse_move(x, y);
        assert_eq!(app.pointer.hover, Hover::MenuSection(section));
    }
    let file = app.hits.menu_sections[0].0;
    let edit = app.hits.menu_sections[1].0;
    click(&mut app, (file.x + 8.0, file.y + 12.0));
    assert_eq!(
        app.overlays.menu_button,
        Some(MenuButton::MenuSection(MenuSection::File))
    );
    app.on_mouse_move(edit.x + 8.0, edit.y + 12.0);
    assert_eq!(
        app.overlays.menu_button,
        Some(MenuButton::MenuSection(MenuSection::Edit))
    );
    assert!(app.menu_mnemonic("v"));
    app.run_menu_command(MenuCommand::ToggleMenuBar);
    paint(&mut app);
    assert!(app.hits.menu_sections.is_empty());
    assert!(app.layout.app_menu_button.w > 0.0);
    assert_eq!(app.layout.editor.y, l.editor.y);
    app.toggle_app_menu();
    assert_eq!(app.overlays.menu_button, Some(MenuButton::AppMenu));
    app.run_menu_command(MenuCommand::ToggleMenuBar);
    paint(&mut app);
    assert_eq!(app.layout.tabs, l.tabs);
    let first = app.hits.tabs[0].tab;
    click(&mut app, (first.x + 18.0, first.y + 10.0));
    assert_eq!(app.editor.active, Some(0));
    paint(&mut app);
    let plus = app.tabs.new_tab;
    click(&mut app, (plus.x + 10.0, plus.y + 10.0));
    assert_eq!(app.editor.tab_count(), 3);
}

fn bookmark_app() -> App {
    let mut app = blank_app(false);
    app.panels.sidebar.legacy_chrome = false;
    app.config.ui_animations = Some(false);
    app.window.app_menu = true;
    app.window.controls = true;
    app.config.status_bar_mode = Some(folio_config::StatusBarMode::Floating);
    app.set_sidebar(false);
    for i in 0..16 {
        app.editor
            .new_empty_tab(&format!("Folio — Design notes for edition {i}"));
    }
    app
}

#[test]
fn bookmark_reselect_from_list_reveals_current_document_after_scrolling() {
    let mut app = bookmark_app();
    app.activate_tab(9);
    paint(&mut app);
    assert!(app.tabs.scroll > 0.0);
    app.tabs.scroll = 0.0;
    paint(&mut app);
    assert!(!app.hits.tabs.iter().any(|h| h.index == 9));

    app.open_tab_list_menu();
    app.run_menu_command(MenuCommand::ShowTab(9));
    paint(&mut app);
    let active = app.hits.tabs.iter().find(|h| h.index == 9).unwrap();
    assert!(active.tab.x >= app.tabs.view.x - 0.5);
    assert!(active.tab.right() <= app.tabs.view.right() + 0.5);
}

#[test]
fn bookmark_closing_short_tab_keeps_long_successor_in_view_after_unlock() {
    let mut app = bookmark_app();
    app.editor.new_empty_tab("A");
    let short = app.editor.active.unwrap();
    app.editor.new_empty_tab("B");
    app.editor
        .new_empty_tab("Folio — A much longer document title");
    app.editor.new_empty_tab("Folio — Another long title");
    app.activate_tab(short);
    paint(&mut app);
    let slot = |app: &App| *app.hits.tabs.iter().find(|h| h.index == short).unwrap();
    let close = slot(&app).close;
    for _ in 0..2 {
        click(&mut app, (close.x + 8.0, close.y + 8.0));
        paint(&mut app);
        assert_eq!(app.editor.active, Some(short));
        assert_eq!(slot(&app).close, close);
    }

    app.on_mouse_move(close.x, app.layout.editor.y + 20.0);
    paint(&mut app);
    assert!(app.tabs.width_lock.is_none());
    assert!(slot(&app).tab.right() <= app.tabs.view.right() + 0.5);
}

#[cfg(target_os = "macos")]
#[test]
fn bookmark_overflow_fades_preserve_native_glass() {
    let mut app = bookmark_app();
    app.window.controls = false;
    app.window.app_menu = false;
    app.window.vibrancy = crate::macos::SidebarVibrancy::Simulated;
    app.activate_tab(9);
    for transparency in [60, 100] {
        app.config.ui_sidebar_transparency = Some(transparency);
        paint(&mut app);
        let view = app.tabs.view;
        assert!(app.tabs.scroll > 24.0 && app.tabs.max_scroll() - app.tabs.scroll > 24.0);
        let renderer = app.frame.renderer.as_ref().unwrap();
        let image = renderer.image().unwrap();
        let scale = renderer.scale_factor();
        let pixel = |x: f32| {
            image.pixels
                [((view.y + 3.0) * scale) as usize * image.width as usize + (x * scale) as usize]
        };
        let glass = pixel(view.x + view.w * 0.5);
        assert!(glass >> 24 < 255);
        assert_eq!(pixel(view.x + 1.0), glass);
        assert_eq!(pixel(view.right() - 2.0), glass);
    }
}

#[test]
fn bookmark_resize_preserves_active_tab_drag_space_and_menu_shortcuts() {
    let mut app = bookmark_app();
    app.activate_tab(9);
    for (w, scale) in [
        (1280., 1.0),
        (800., 1.25),
        (680., 1.5),
        (380., 2.0),
        (1024., 1.25),
    ] {
        app.frame
            .renderer
            .as_mut()
            .unwrap()
            .resize_offscreen(w, 520.0, scale);
        app.measure_fonts();
        paint(&mut app);
        let l = app.layout;
        let list = app.tabs.list.unwrap();
        assert!(l.view_header.h == 0.0 && app.tabs.new_tab.right() <= list.x);
        assert!(list.right() <= l.tabs.right() + 0.5);
        assert!(app.tabs.view.right() < app.tabs.new_tab.x);
        assert!(l.tabs.bottom() <= l.editor.y);
        let active = app.hits.tabs.iter().find(|h| h.index == 9).unwrap();
        assert!(
            active.tab.x >= app.tabs.view.x - 0.5,
            "{w} {:?}",
            active.tab
        );
        assert!(active.tab.right() <= app.tabs.view.right() + 0.5);
        assert_eq!(
            app.hover_at(active.close.x + 8.0, active.close.y + 8.0),
            Hover::Tab(9, true)
        );
        for offset in 5..=68 {
            let x = l.controls.x - offset as f32;
            assert!(app.over_title_bar(x, 16.0), "{w} {x}");
            assert!(app.title_bar_double_click_zooms(x), "{w} {x}");
        }
        if w == 680.0 {
            assert!(l.menu_bar.w > 0.0 && l.tabs.y >= l.menu_bar.bottom());
        }
        if w == 380.0 {
            assert!(l.app_menu_button.w > 0.0 && l.menu_bar.w == 0.0);
        }
        assert!(app.menu_mnemonic("v"));
        assert_eq!(
            app.overlays.menu_button,
            Some(MenuButton::MenuSection(MenuSection::View))
        );
        app.dismiss_popup();
    }
    let tab = app.hits.tabs.iter().find(|h| h.index == 9).unwrap().close;
    click(&mut app, (tab.x + 8.0, tab.y + 8.0));
    assert_eq!(app.editor.tab_count(), 15);
}

#[test]
fn bookmark_split_and_native_title_keep_tab_actions_reachable() {
    let mut app = bookmark_app();
    app.window.controls = false;
    paint(&mut app);
    assert_eq!(app.layout.menu_bar.y, app.layout.tabs.y);
    assert_eq!(app.layout.controls.w, 0.0);
    app.window.app_menu = false;
    paint(&mut app);
    assert_eq!(app.layout.menu_bar, Rect::default());
    assert!(app.layout.tabs.x >= crate::layout::traffic_lights_end());
    assert_eq!(app.layout.editor.y, app.caption_height());
    assert!(app.run_action(crate::keymap::Action::SplitRight));
    paint(&mut app);
    assert_eq!(app.panes.rects.len(), 2);
    for pane in &app.panes.rects {
        assert!(pane.tabs.w > 0.0 && pane.tabs.x >= pane.whole.x);
        assert!(pane.tabs.right() <= pane.whole.right());
        assert_eq!(pane.tabs.bottom(), pane.editor.y);
    }
}

#[test]
fn bookmark_english_menu_uses_measured_widths() {
    // 界面语言由进程共享，在子进程中切换，避免改变并行运行的其他测试。
    if std::env::var_os("FOLIO_BOOKMARK_EN_TEST").is_none() {
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", std::thread::current().name().unwrap()])
            .env("FOLIO_BOOKMARK_EN_TEST", "1")
            .status()
            .unwrap();
        assert!(status.success());
        return;
    }
    let mut app = bookmark_app();
    folio_i18n::set_locale(folio_i18n::Locale::EnUs);
    for w in [1280., 700.] {
        app.frame
            .renderer
            .as_mut()
            .unwrap()
            .resize_offscreen(w, 600., 1.25);
        paint(&mut app);
        assert_eq!(MenuSection::File.title(), "File");
        assert_eq!(app.hits.menu_sections.len(), MenuSection::ALL.len());
        let renderer = app.frame.renderer.as_ref().unwrap();
        for &(r, section) in &app.hits.menu_sections {
            assert!(r.w >= renderer.measure(FontKind::Ui, app.fonts.ui, section.title()) + 6.0);
            assert!(r.right() <= app.layout.menu_bar.right());
            assert_eq!(
                r.intersect(app.tabs.view).w * r.intersect(app.tabs.view).h,
                0.0
            );
        }
        assert_eq!(app.layout.tabs.y == 0.0, w == 1280.);
    }
}

#[test]
fn bookmark_desktop_tools_stay_next_to_the_documents() {
    let dir = sample_folder("bookmark-desktop");
    let mut app = blank_app(false);
    app.panels.sidebar.legacy_chrome = false;
    app.config.ui_animations = Some(false);
    app.restore_panel_width();
    app.restore_sidebar_for_window();
    app.ensure_default_home_tab();
    for name in ["出行计划.md", "读书笔记摘录.md", "旅行札记.md"] {
        let file = dir.join(name);
        std::fs::write(&file, "# 山间手记\n\n清晨推开窗，薄雾正沿着山脊慢慢散去。").unwrap();
        app.open_path(&file);
    }
    app.set_preview_mode(folio_editor::PreviewMode::Preview);
    app.window.app_menu = true;
    app.window.controls = true;
    shoot(&mut app, "bookmark-windows");
    check_bookmark_group(&mut app);
    app.window.app_menu = false;
    app.window.controls = false;
    shoot(&mut app, "bookmark-mac");
    check_bookmark_group(&mut app);
    app.select_theme(true);
    shoot(&mut app, "bookmark-mac-dark");
    assert_eq!(app.hits.tabs.len(), 3);
    assert_eq!(app.layout.view_header.h, 0.0);
    assert!(app.layout.sidebar_button.w > 0.0);
    let first = app.hits.tabs[0].tab;
    click(&mut app, (first.x + 14.0, first.y + 10.0));
    paint(&mut app);
    assert_eq!(app.editor.active, Some(0));
    assert!(!app.tabs.bookmark.moving());
    check_bookmark_group(&mut app);
    let close = app.hits.tabs[0].close;
    let at = (close.x + 8.0, close.y + 8.0);
    for remaining in [2, 1] {
        click(&mut app, at);
        paint(&mut app);
        assert_eq!(app.editor.tab_count(), remaining);
        assert_eq!(app.hits.tabs[0].close, close);
        assert!(app.tabs.view.right() < app.tabs.new_tab.x);
    }
}

fn check_bookmark_group(app: &mut App) {
    let plus = app.tabs.new_tab;
    let list = app.tabs.list.unwrap();
    let more = app.layout.doc_actions;
    let last = app.hits.tabs.last().unwrap().tab;
    assert!(
        (12.0..=18.0).contains(&(plus.x - last.right())),
        "{last:?} {plus:?}"
    );
    assert!(
        (0.0..=6.0).contains(&(list.x - plus.right())),
        "{plus:?} {list:?}"
    );
    assert!(
        (0.0..=6.0).contains(&(more.x - list.right())),
        "{list:?} {more:?}"
    );
    app.relayout();
    assert_eq!(app.layout.doc_actions, more);
    for (button, menu) in [(more, MenuButton::DocMore), (list, MenuButton::TabList)] {
        let (x, y) = (button.x + 12.0, button.y + 12.0);
        assert!(app.caption_controls().iter().any(|c| c.contains(x, y)));
        click(app, (x, y));
        assert_eq!(app.overlays.menu_button, Some(menu));
        app.dismiss_popup();
    }
    if app.window.controls {
        assert!(app.over_title_bar(more.right() + 40.0, 16.0));
    }
}

//! 文稿侧栏、独立阅读窗口和原有目录视图的 Markdown 大纲。

use web_time::{Duration, Instant};

use super::*;
use crate::app::{OutlineDisplay, OutlineTarget};
use crate::keymap::Action;

fn settle(app: &mut App) {
    for _ in 0..8 {
        app.wait_for_markdown();
        paint(app);
    }
}

// 文档改动后推进到大纲刷新时间，避免点击结果取决于离屏绘制耗时。
fn refresh_outline(app: &mut App) {
    if let Some(due) = app.sync_outline(Instant::now()) {
        app.sync_outline(due);
    }
}

fn hit_rect(app: &App, target: OutlineTarget) -> Rect {
    app.hits
        .outline
        .iter()
        .find(|(_, t)| *t == target)
        .unwrap_or_else(|| panic!("missing outline hit target {target:?}"))
        .0
}

#[test]
fn document_sidebar_starts_open_remembers_collapse_and_accepts_an_empty_draft() {
    let mut app = blank_app(false);
    app.panels.sidebar.legacy_chrome = false;
    app.window.app_menu = true;
    app.window.controls = true;
    app.config.ui_layout_preset = Some(folio_config::LayoutPreset::Workbench);
    app.restore_panel_width();
    app.restore_sidebar_for_window();
    app.new_file();
    shoot(&mut app, "document-sidebar-files");
    assert!(app.sidebar_open());
    assert_eq!(app.layout.sidebar.w, 270.0);
    assert!(app.editor.root().is_none());
    assert_eq!(
        app.sidebar_views(),
        [SidebarView::Files, SidebarView::Outline]
    );
    let tabs = app.sidebar_tabs();
    let (files, outline) = (tabs[0].0, tabs[1].0);
    assert!(files.right() <= outline.x);
    assert!(outline.y >= app.layout.menu_bar.bottom());
    let nav = &app.panels.sidebar.navigation;
    assert!(files.bottom() <= app.layout.tree.y);
    assert!(nav.open_tabs.is_empty());
    assert_eq!(nav.open_folder, Rect::default());
    assert!(nav.choose_folder.h > 0.0);
    let button = nav.choose_folder;
    assert!(!app.document_footer_visible());
    let x = button.x + button.w * 0.5;
    assert_eq!(
        app.notebook_sidebar_at(x, button.y + 8.0),
        Some(crate::app::workspace::notebook::SidebarTarget::Background)
    );
    let tree = app.layout.tree;
    app.on_mouse_move(x, button.y - 20.0);
    shoot(&mut app, "document-folder-reveal");
    assert!(app.document_footer_visible());
    assert_eq!(app.layout.tree, tree);
    app.on_mouse_move(x, button.y + 8.0);
    assert_eq!(
        app.notebook_sidebar_at(x, button.y + 8.0),
        Some(crate::app::workspace::notebook::SidebarTarget::OpenFolder)
    );
    app.cursor_left();
    assert!(!app.document_footer_visible());

    click(&mut app, (outline.x + 10.0, outline.y + 10.0));
    shoot(&mut app, "document-sidebar-outline");
    assert!(app.state.sidebar_outline);
    assert_eq!(app.panels.outline.display, OutlineDisplay::Sidebar);
    assert_eq!(app.layout.outline.y, outline.bottom());
    assert_eq!(app.focus, Focus::Editor);
    assert!(app.panels.outline.items.is_empty());
    assert!(app.panels.sidebar.navigation.open_tabs.is_empty());
    app.toggle_sidebar();
    app.restore_sidebar_for_window();
    paint(&mut app);
    assert!(!app.sidebar_open());
    assert_eq!(app.layout.outline, Rect::default());
    app.toggle_sidebar();
    app.panels.sidebar.motion = None;
    paint(&mut app);
    assert!(app.sidebar_outline_selected());
    click(&mut app, (files.x + 10.0, files.y + 10.0));
    paint(&mut app);
    assert!(!app.state.sidebar_outline);
    assert_eq!(app.panels.sidebar.view, SidebarView::Files);
    assert_eq!(app.focus, Focus::Editor);
    assert_eq!(app.layout.outline, Rect::default());
}

#[test]
fn document_sidebar_keeps_the_code_language_selector_inside_the_editor() {
    let mut app = blank_app(false);
    app.panels.sidebar.legacy_chrome = false;
    app.window.app_menu = true;
    app.window.controls = true;
    app.restore_panel_width();
    app.restore_sidebar_for_window();
    app.new_file_with_text("# Folio\n\n## 示例\n\n```shell\necho \"Hello, Folio!\"\n```\n");
    app.set_preview_mode(folio_editor::PreviewMode::Preview);
    app.show_outline();
    settle(&mut app);
    app.track_words();
    app.poll_words();
    shoot(&mut app, "document-writing");
    assert!(app.editor.root().is_none());
    assert_eq!(app.panels.outline.items.len(), 2);
    let code = app.hits.markdown_codes[0];
    let (language, _) = app
        .hits
        .markdown_links
        .iter()
        .find(|(_, url)| url.starts_with(folio_richtext::layout::CODE_LANG))
        .expect("language selector");
    assert!(language.y >= code.bottom());
    assert!(language.x >= app.layout.sidebar.right());
    assert!(language.right() <= app.layout.editor.right());
}

#[test]
fn document_sidebar_jumps_to_a_single_heading_in_source_and_preview() {
    let mut app = blank_app(true);
    app.panels.sidebar.legacy_chrome = false;
    app.new_file_with_text("Introduction.\n\n## Heading\n\nBody.\n");
    app.restore_sidebar_for_window();
    for mode in [
        folio_editor::PreviewMode::Source,
        folio_editor::PreviewMode::Preview,
    ] {
        app.set_preview_mode(mode);
        app.select(0, 0);
        settle(&mut app);
        assert!(app.desktop_menu_state(Action::ShowOutline).enabled);
        app.run_action(Action::ShowOutline);
        settle(&mut app);
        assert_eq!(app.panels.outline.display, OutlineDisplay::Sidebar);
        assert_eq!(app.layout.outline_rail, Rect::default());
        let row = hit_rect(&app, OutlineTarget::Row(0));
        assert!(row.right() <= app.layout.sidebar.right());
        assert!(row.x >= app.layout.sidebar.x);
        click(&mut app, (row.x + 8.0, row.y + 8.0));
        settle(&mut app);
        let doc = app.editor.active().unwrap();
        assert_eq!(doc.text().pos_to_line_col(doc.selection.head).0, 2);
        assert_eq!(app.focus, Focus::Editor);
    }
    app.config.outline = Some(false);
    app.outline_disabled();
    paint(&mut app);
    assert_eq!(app.sidebar_views(), [SidebarView::Files]);
    assert_eq!(app.panels.sidebar.view, SidebarView::Files);
    assert!(app.hits.outline.is_empty());
}

#[test]
fn narrow_document_sidebar_accepts_outline_clicks_without_covering_the_editor_after_jump() {
    let mut app = blank_app(false);
    app.panels.sidebar.legacy_chrome = false;
    app.window.app_menu = true;
    app.new_file_with_text("# Top\n\n## Next\n");
    app.set_preview_mode(folio_editor::PreviewMode::Source);
    app.frame
        .renderer
        .as_mut()
        .unwrap()
        .resize_offscreen(560.0, 700.0, SCALE);
    paint(&mut app);
    app.restore_sidebar_for_window();
    app.show_outline();
    shoot(&mut app, "document-sidebar-narrow");
    assert!(app.panels.sidebar.peek);
    let row = hit_rect(&app, OutlineTarget::Row(1));
    click(&mut app, (row.x + 8.0, row.y + 8.0));
    paint(&mut app);
    assert!(!app.panels.sidebar.peek);
    let doc = app.editor.active().unwrap();
    assert_eq!(doc.text().pos_to_line_col(doc.selection.head).0, 2);
}

#[test]
fn outline_only_renders_for_markdown_files_with_headings() {
    let dir = sample_folder("outline-markdown-only");
    let py = dir.join("tool.py");
    let json = dir.join("data.json");
    let empty_md = dir.join("empty.md");
    let md = dir.join("note.md");
    std::fs::write(&py, "class Path:\n    def resolve(self):\n        pass\n").unwrap();
    std::fs::write(&json, "{\"a\": 1}\n").unwrap();
    std::fs::write(&empty_md, "Just a plain paragraph without headings.\n").unwrap();
    std::fs::write(
        &md,
        "# Top Heading\n\nIntro paragraph.\n\n## Sub Section\n\nBody.\n",
    )
    .unwrap();

    let mut app = app_with(&py, false);
    paint(&mut app);
    assert!(!app.markdown_outline_eligible());
    assert_eq!(app.panels.outline.display, OutlineDisplay::Hidden);
    assert!(app.panels.outline.items.is_empty());
    assert_eq!(app.layout.outline.w, 0.0);
    assert_eq!(app.layout.outline_rail.w, 0.0);

    app.open_path(&json);
    paint(&mut app);
    assert!(!app.markdown_outline_eligible());
    assert_eq!(app.panels.outline.display, OutlineDisplay::Hidden);
    assert_eq!(app.layout.outline.w, 0.0);
    assert_eq!(app.layout.outline_rail.w, 0.0);

    app.open_path(&empty_md);
    app.set_preview_mode(folio_editor::PreviewMode::Preview);
    settle(&mut app);
    assert!(app.markdown_outline_eligible());
    assert_eq!(app.panels.outline.display, OutlineDisplay::Hidden);
    assert!(app.panels.outline.items.is_empty());
    assert_eq!(app.layout.outline.w, 0.0);
    assert_eq!(app.layout.outline_rail.w, 0.0);

    app.open_path(&md);
    app.set_preview_mode(folio_editor::PreviewMode::Preview);
    settle(&mut app);
    assert!(app.markdown_outline_eligible());
    assert_eq!(app.panels.outline.display, OutlineDisplay::Ticks);
    assert_eq!(app.panels.outline.items.len(), 2);
    assert!(app.layout.outline_rail.w > 0.0);
    assert_eq!(app.layout.outline.w, 0.0);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn outline_closes_at_one_heading_and_returns_on_undo() {
    let path = sample_folder("outline-threshold").join("note.md");
    std::fs::write(&path, "# Title\n\n## Section\n").unwrap();
    let mut app = app_with(&path, false);
    app.set_preview_mode(folio_editor::PreviewMode::Source);
    app.panels.outline.pinned = true;
    app.show_outline();
    assert!(app.panels.outline.popover_forced);

    app.select(0, 2);
    app.run(Command::Insert(" ".into()));
    refresh_outline(&mut app);
    assert_eq!(app.panels.outline.items.len(), 1);
    assert_eq!(app.panels.outline.display, OutlineDisplay::Hidden);
    assert!(!app.panels.outline.popover_open);
    assert!(!app.desktop_menu_state(Action::ShowOutline).enabled);
    app.show_outline();
    assert_eq!(app.focus, Focus::Editor);
    assert!(app.panels.outline.pinned);

    app.run(Command::Undo);
    refresh_outline(&mut app);
    assert!(app.outline_view_available());
    app.show_outline();
    assert_eq!(app.panels.outline.display, OutlineDisplay::Popover);
}

#[test]
fn markdown_outline_hover_popover_pin_dock_jump_and_responsive_fallback() {
    let dir = sample_folder("outline-linear-flow");
    let md = dir.join("guide.md");
    std::fs::write(
        &md,
        "# Overview\n\nParagraph 1.\n\n## Details\n\nParagraph 2.\n\n### Deep Dive\n\nParagraph 3.\n",
    )
    .unwrap();

    let mut app = blank_app(false);
    app.panels.sidebar.legacy_chrome = false;
    app.init_standalone_doc();
    app.open_path(&md);
    app.set_preview_mode(folio_editor::PreviewMode::Preview);
    settle(&mut app);

    assert_eq!(app.panels.outline.display, OutlineDisplay::Ticks);
    assert!(!app.panels.outline.pinned);
    assert!(app.panels.outline.can_dock);
    let editor_before = (app.layout.editor.x, app.layout.editor.w);

    // 1. 悬停左侧刻度线，浮出圆角目录卡片（不挤压正文宽度）。
    let rail = app.layout.outline_rail;
    assert!(rail.w > 0.0);
    app.on_mouse_move(rail.x + rail.w * 0.5, rail.y + rail.h * 0.5);
    settle_hover(&mut app);
    app.panels.outline.popover_motion = None;
    paint(&mut app);
    assert_eq!(app.panels.outline.display, OutlineDisplay::Popover);
    assert!(app.layout.outline.w > 0.0);
    assert_eq!((app.layout.editor.x, app.layout.editor.w), editor_before);

    // 2. 点击右上角固定按钮，切换为无边框停靠模式，正文位置仍然不动。
    let pin = hit_rect(&app, OutlineTarget::Pin);
    click(&mut app, (pin.x + pin.w * 0.5, pin.y + pin.h * 0.5));
    paint(&mut app);
    assert!(app.panels.outline.pinned);
    assert_eq!(app.panels.outline.display, OutlineDisplay::Docked);
    assert!(app.layout.outline.w > 0.0);
    assert_eq!((app.layout.editor.x, app.layout.editor.w), editor_before);

    // 3. 点击标题行跳转到对应标题位置。
    let row1 = hit_rect(&app, OutlineTarget::Row(1));
    click(&mut app, (row1.x + row1.w * 0.5, row1.y + row1.h * 0.5));
    settle(&mut app);
    assert_eq!(app.focus, Focus::Editor);
    let doc = app.editor.active().unwrap();
    assert!(doc.text().pos_to_line_col(doc.selection.head).0 >= 4);

    // 4. 窄屏下自动回退为刻度线或边缘触发，不遮挡正文。
    app.frame.renderer =
        Some(Renderer::offscreen(760.0, 700.0, SCALE, app.palette.frame_bg, None, None).unwrap());
    app.relayout();
    paint(&mut app);
    assert!(!app.panels.outline.can_dock);
    assert_ne!(app.panels.outline.display, OutlineDisplay::Docked);

    // 5. 恢复宽屏自动还原停靠；取消固定并在鼠标离开延迟后收回到刻度线。
    app.frame.renderer =
        Some(Renderer::offscreen(1280.0, 820.0, SCALE, app.palette.frame_bg, None, None).unwrap());
    app.relayout();
    paint(&mut app);
    assert_eq!(app.panels.outline.display, OutlineDisplay::Docked);

    app.on_mouse_move(
        app.layout.outline.x + app.layout.outline.w * 0.5,
        app.layout.outline.y + 16.0,
    );
    paint(&mut app);
    let unpin = hit_rect(&app, OutlineTarget::Pin);
    click(&mut app, (unpin.x + unpin.w * 0.5, unpin.y + unpin.h * 0.5));
    paint(&mut app);
    assert!(!app.panels.outline.pinned);
    assert_eq!(app.panels.outline.display, OutlineDisplay::Popover);

    // 鼠标移入正文区域并等待 leave_at 到期后平滑收起回刻度线。
    app.on_mouse_move(
        app.layout.editor.right() - 40.0,
        app.layout.editor.y + 120.0,
    );
    let _ = app.outline_hover_tick(Instant::now() + Duration::from_millis(200));
    app.panels.outline.popover_motion = None;
    paint(&mut app);
    assert_eq!(app.panels.outline.display, OutlineDisplay::Ticks);

    // 6. 快捷键 ShowOutline 在宽屏切换固定停靠。
    app.run_action(Action::ShowOutline);
    paint(&mut app);
    assert!(app.panels.outline.pinned);
    assert_eq!(app.panels.outline.display, OutlineDisplay::Docked);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn narrow_edge_only_outline_trigger_matches_card_y_and_hides_pin() {
    let dir = sample_folder("outline-narrow-edge");
    let md = dir.join("guide.md");
    let filler = "Paragraph filler line.\n\n".repeat(16);
    std::fs::write(
        &md,
        format!("# Overview\n\n## Details\n\n{filler}Bottom paragraph.\n"),
    )
    .unwrap();

    let mut app = blank_app(false);
    app.panels.sidebar.legacy_chrome = false;
    app.init_standalone_doc();
    app.open_path(&md);
    app.set_preview_mode(folio_editor::PreviewMode::Preview);
    app.panels.outline.pinned = true;
    app.frame.renderer =
        Some(Renderer::offscreen(500.0, 800.0, SCALE, app.palette.frame_bg, None, None).unwrap());
    app.relayout();
    settle(&mut app);

    assert!(!app.panels.outline.can_dock);
    assert_eq!(app.panels.outline.display, OutlineDisplay::EdgeOnly);
    let rail = app.layout.outline_rail;
    let bar_x_before = app
        .preview
        .markdown
        .blocks
        .hits
        .last()
        .map(|h| h.bar_x)
        .expect("block hits");

    // 1. Hovering below the card's vertical range near the left edge must NOT open the outline.
    app.on_mouse_move(rail.x + 4.0, rail.bottom() + 60.0);
    paint(&mut app);
    assert_eq!(app.panels.outline.display, OutlineDisplay::EdgeOnly);
    assert!(!app.panels.outline.popover_open);

    // 2. Hovering within edge_rail opens the popover without Pin and without shifting bar_x.
    app.on_mouse_move(rail.x + 4.0, rail.y + 16.0);
    settle_hover(&mut app);
    app.panels.outline.popover_motion = None;
    paint(&mut app);
    assert_eq!(app.panels.outline.display, OutlineDisplay::Popover);
    assert!(app.panels.outline.popover_open);
    assert!(
        !app.hits
            .outline
            .iter()
            .any(|(_, t)| *t == OutlineTarget::Pin),
        "Pin button must stay hidden when outline cannot dock"
    );
    let bar_x_after = app
        .preview
        .markdown
        .blocks
        .hits
        .last()
        .map(|h| h.bar_x)
        .expect("block hits");
    assert_eq!(bar_x_before, bar_x_after);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn narrow_split_pane_source_mode_and_base_view_never_overlap_content_with_outline() {
    let dir = sample_folder("outline-no-overlap");
    let md = dir.join("01-安装与平台支持.md");
    std::fs::write(
        &md,
        "# 安装与平台支持\n\n## Windows\n\n正文内容。\n\n## macOS\n\n更多说明。\n",
    )
    .unwrap();
    let base = dir.join("tasks.base");
    std::fs::write(
        &base,
        "views:\n  - type: table\n    name: 值班表\n    order:\n      - file.name\n",
    )
    .unwrap();

    // 1. 约 1060 点宽窗口 + 侧栏展开 + 左右平分：两侧窗格均降级为 EdgeOnly（不绘制刻度或按钮），不压标题首字。
    let mut app = blank_app(false);
    app.panels.sidebar.legacy_chrome = false;
    app.open_folder_now(&dir);
    app.open_path(&md);
    app.set_preview_mode(folio_editor::PreviewMode::Preview);
    app.set_sidebar(true);
    app.panels.sidebar.motion = None;
    app.frame.renderer =
        Some(Renderer::offscreen(1060.0, 720.0, SCALE, app.palette.frame_bg, None, None).unwrap());
    app.run_action(Action::SplitRight);
    app.relayout();
    settle(&mut app);
    assert_eq!(app.panes.rects.len(), 2);
    for pane in app.panes.rects.clone() {
        app.focus_pane(pane.id);
        app.relayout();
        settle(&mut app);
        assert_eq!(
            app.panels.outline.display,
            OutlineDisplay::EdgeOnly,
            "narrow split pane should not render visible outline controls over heading"
        );
        assert!(!app.panels.outline.ticks_visible);
        assert_eq!(app.panels.outline.visual_rect.w, 0.0);
    }

    // 窄分屏悬停边缘唤出大纲浮层动画期间也不得闪绘刻度线。
    let rail = app.layout.outline_rail;
    app.on_mouse_move(rail.x + 4.0, rail.y + 16.0);
    settle_hover(&mut app);
    paint(&mut app);
    assert_eq!(app.panels.outline.display, OutlineDisplay::Popover);
    assert!(
        !app.panels.outline.ticks_visible,
        "EdgeOnly popover transition must not draw ticks in narrow split pane"
    );
    app.panels.outline.popover_open = false;
    app.panels.outline.popover_motion = None;

    // 2. 取消分屏并切到宽屏：显示刻度线时，最右侧刻度与正文列左缘之间至少保留 16 px 留白。
    app.run_action(Action::Unsplit);
    app.frame.renderer =
        Some(Renderer::offscreen(1200.0, 720.0, SCALE, app.palette.frame_bg, None, None).unwrap());
    app.relayout();
    settle(&mut app);
    assert_eq!(app.panels.outline.display, OutlineDisplay::Ticks);
    assert!(app.panels.outline.ticks_visible);
    let col = app.markdown_column(app.layout.editor);
    let tick_right = app.layout.outline_rail.x + 16.0 + 16.0;
    assert!(
        tick_right <= col.left - 16.0,
        "outline ticks right={tick_right} should stay well clear of heading left={}",
        col.left
    );

    // 3. 源码模式下大纲默认隐藏，绝不压住左侧行号区。
    app.set_preview_mode(folio_editor::PreviewMode::Source);
    app.relayout();
    settle(&mut app);
    assert_eq!(app.panels.outline.display, OutlineDisplay::Hidden);
    assert_eq!(app.layout.outline_rail.w, 0.0);

    // 4. 独立打开 `.base` 视图（侧栏展开与收起两种状态）：大纲完全隐藏，绝不压住「值班表」视图名。
    app.open_path(&base);
    for sidebar_open in [true, false] {
        app.set_sidebar(sidebar_open);
        app.panels.sidebar.motion = None;
        app.panels.outline.pinned = false;
        app.relayout();
        paint(&mut app);
        assert!(!app.markdown_outline_eligible());
        assert_eq!(app.panels.outline.display, OutlineDisplay::Hidden);
        assert_eq!(app.layout.outline, Rect::default());
        assert_eq!(app.layout.outline_rail, Rect::default());
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn crossing_the_rail_does_not_capture_a_checkbox_click() {
    let dir = sample_folder("hover-outline");
    let path = dir.join("guide.md");
    let mut text = String::from("# Title\n\n## Details\n\n- [ ] Confirm\n\n");
    for i in 1..20 {
        text.push_str(&format!("## Section {i}\n\n"));
    }
    std::fs::write(&path, text).unwrap();
    let mut app = blank_app(false);
    app.panels.sidebar.legacy_chrome = false;
    app.frame.renderer =
        Some(Renderer::offscreen(1100.0, 650.0, SCALE, app.palette.frame_bg, None, None).unwrap());
    app.open_folder_now(&dir);
    app.open_path(&path);
    app.set_preview_mode(folio_editor::PreviewMode::Preview);
    settle(&mut app);
    let rail = app.layout.outline_rail;
    let (x, y) = (rail.x + rail.w / 2.0, rail.y + rail.h / 2.0);
    let check = app.hits.markdown_links[0].0;
    let pt = (check.x + check.w / 2.0, check.y + check.h / 2.0);
    assert!(
        app.outline_popover_rect().contains(pt.0, pt.1),
        "{:?} {pt:?}",
        app.outline_popover_rect()
    );
    app.on_mouse_move(x, y);
    paint(&mut app);
    assert!(!app.panels.outline.popover_open);
    app.on_mouse_move(pt.0, pt.1);
    settle_hover(&mut app);
    paint(&mut app);
    assert!(!app.panels.outline.popover_open);
    click(&mut app, pt);
    assert!(
        app.editor
            .active()
            .unwrap()
            .text()
            .rope()
            .unwrap()
            .to_string()
            .contains("[x]")
    );
    refresh_outline(&mut app);
    settle(&mut app);
    app.on_mouse_move(x, y);
    settle_hover(&mut app);
    assert!(app.panels.outline.popover_open);

    // 在刻度上停留到卡片刚出现，点到仍在滑动的标题也不能跳转或触发下方的控件。
    use crate::app::animation::{Clock, POPUP_IN};
    app.panels.outline.popover_motion = Some((0.0, Clock::stopped(POPUP_IN, POPUP_IN / 2)));
    paint(&mut app);
    let row = hit_rect(&app, OutlineTarget::Row(4));
    let pos = (row.x + 6.0, row.y + 1.0);
    let head = app.editor.active().unwrap().selection.head;
    click(&mut app, pos);
    assert_eq!(app.editor.active().unwrap().selection.head, head);
    assert!(!matches!(app.pointer.hover, Hover::Outline(_)));

    // 滑出时正文的任务框已经重新进入布局，但仍被卡片遮住。
    app.dismiss_outline_popover();
    app.panels.outline.popover_motion = Some((1.0, Clock::stopped(POPUP_IN, POPUP_IN / 2)));
    app.relayout();
    paint(&mut app);
    assert!(app.hits.markdown_links[0].0.contains(pt.0, pt.1));
    let revision = app.editor.active().unwrap().revision;
    click(&mut app, pt);
    assert_eq!(app.editor.active().unwrap().revision, revision);

    app.panels.outline.popover_motion = None;
    paint(&mut app);
    app.on_mouse_move(x, y);
    settle_hover(&mut app);
    paint(&mut app);
    assert_eq!(
        app.hover_at(pos.0, pos.1),
        Hover::Outline(OutlineTarget::Row(4))
    );
    click(&mut app, pos);
    assert_ne!(app.editor.active().unwrap().selection.head, head);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn document_sidebar_lists_only_open_files_and_confirms_a_dirty_close() {
    fn wait_for_count(app: &mut App) {
        app.track_words();
        for _ in 0..100 {
            app.poll_words();
            if app.word_count().is_some_and(|(words, _)| words > 0) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("document word count did not arrive");
    }

    let root = folio_config::files::canonicalize(sample_folder("open-documents")).unwrap();
    let mut app = blank_app(false);
    app.panels.sidebar.legacy_chrome = false;
    app.window.app_menu = true;
    app.window.controls = true;
    app.config.auto_save = Some(folio_config::AutoSave::Off);
    app.state.recent = vec![root.clone()];
    app.config.ui_layout_preset = Some(folio_config::LayoutPreset::Workbench);
    App::apply_preview_state(&mut app.editor, &app.state);
    app.restore_panel_width();
    app.restore_sidebar_for_window();
    app.ensure_default_home_tab();
    let content = r#"# 山间手记

清晨推开窗，雾正沿着山脊慢慢散去。沿溪向北走一段，能听见水声，也能闻到雨后松针的气味。

## 林间小路

从木桥出发，到山顶的茶园大约需要 **四十分钟**。沿途有几个适合停下来的地方。

- 石桥旁的浅滩，水清得能看见河床上的细沙
- 松林尽头的长椅，正好能望见远处的村庄
- 山顶的茶室，午后才有阳光落进来

> 记得带上速写本。山里的光线变得很快。

## 随身清单

| 物品 | 数量 | 备注 |
| --- | --- | --- |
| 速写本 | 1 本 | 空白内页 |
| 铅笔 | 2 支 | HB 和 2B |

```python
for place in ["石桥", "松林", "茶园"]:
    print(place)
```
"#;
    for name in ["出行计划.md", "读书笔记.md", "旅行札记.md"] {
        let file = root.join(name);
        std::fs::write(&file, content).unwrap();
        app.open_path(&file);
    }
    app.set_preview_mode(folio_editor::PreviewMode::Preview);
    settle(&mut app);
    wait_for_count(&mut app);
    shoot(&mut app, "document-files");
    let light = app.layout.tabs;
    app.select_theme(true);
    settle(&mut app);
    shoot(&mut app, "document-files-dark");
    assert_eq!(light, app.layout.tabs);
    app.select_theme(false);
    settle(&mut app);
    let nav = &app.panels.sidebar.navigation;
    assert!(app.panels.sidebar.browser.is_none());
    assert_eq!(nav.open_folder, Rect::default());
    assert_eq!(nav.open_tabs.len(), 3);
    assert!(nav.choose_folder.y >= nav.open_tabs[2].0.bottom());
    let row = nav.open_tabs[0].0;
    let dir = root.join("手记");
    let nested = dir.join("旅行").join("春日");
    std::fs::create_dir_all(&nested).unwrap();
    std::fs::create_dir_all(dir.join("读书")).unwrap();
    std::fs::write(nested.join("山间手记.md"), content).unwrap();
    std::fs::write(nested.join("湖畔散步.md"), "# 湖畔散步").unwrap();
    std::fs::write(dir.join("旅行").join("春游路线.md"), "# 春游路线").unwrap();
    std::fs::write(dir.join("随笔.md"), "# 随笔").unwrap();
    app.open_path(&dir);
    for index in [0, 1, 2] {
        paint(&mut app);
        let entry = app.tree_rows().row(index).0;
        press(&mut app, entry);
    }
    settle(&mut app);
    assert_eq!(
        app.editor.active().unwrap().path.as_ref(),
        Some(&nested.join("山间手记.md"))
    );
    app.on_mouse_move(app.layout.editor.x + 50.0, 350.0);
    wait_for_count(&mut app);
    shoot(&mut app, "document-tree");
    let close_folder = app.panels.sidebar.navigation.close_folder;
    press(&mut app, close_folder);
    assert!(app.panels.sidebar.browser.is_none());
    assert_eq!(app.panels.sidebar.navigation.open_tabs.len(), 4);
    press(&mut app, row);
    assert_eq!(app.editor.active().unwrap().name(), "出行计划.md");
    app.run(Command::Insert("待保存".into()));
    app.finish_live_edit();
    let draft = app.editor.active().unwrap().id;
    paint(&mut app);
    let close = crate::app::workspace::notebook::Navigation::close_button(row);
    press(&mut app, close);
    assert_eq!(app.closing.prompt.as_ref().unwrap().dirty, [draft]);
    app.answer_save_prompt(SaveChoice::Cancel);
    assert!(app.editor.document(draft).unwrap().is_dirty());
    assert_eq!(
        std::fs::read(root.join("出行计划.md")).unwrap(),
        content.as_bytes()
    );
}

#[test]
fn document_sidebar_scrolls_beyond_six_files_and_keeps_manual_scroll() {
    let root = folio_config::files::canonicalize(sample_folder("scroll-documents")).unwrap();
    let mut app = blank_app(false);
    app.panels.sidebar.legacy_chrome = false;
    app.restore_sidebar_for_window();
    for index in 0..10 {
        let file = root.join(format!("file-{index}.md"));
        std::fs::write(&file, "# Sample").unwrap();
        app.open_path(&file);
    }
    paint(&mut app);
    app.layout.sidebar.h = 220.0;
    app.place_notebook_sidebar();
    assert_eq!(app.panels.sidebar.navigation.open_tabs.last().unwrap().1, 9);
    assert!(app.panels.tree.scroll > 0.0);
    app.panels.tree.scroll = 0.0;
    app.place_notebook_sidebar();
    assert_eq!(app.panels.sidebar.navigation.open_tabs[0].1, 0);
    assert_eq!(app.panels.tree.scroll, 0.0);
}

#[test]
fn document_sidebar_selection_glides_without_moving_its_hit_targets() {
    let root = sample_folder("glide-documents");
    let mut app = blank_app(false);
    app.panels.sidebar.legacy_chrome = false;
    app.config.ui_animations = Some(true);
    app.restore_sidebar_for_window();
    for file in ["第一张.md", "第二张.md", "第三张.md"] {
        let file = root.join(file);
        std::fs::write(&file, "# 记录").unwrap();
        app.open_path(&file);
    }
    paint(&mut app);
    let tabs = app.panels.sidebar.navigation.open_tabs.clone();
    assert_eq!(tabs.len(), 3);
    assert!(!app.motion.sidebar_pill.get().animating());
    press(&mut app, tabs[0].0);
    paint(&mut app);
    assert_eq!(app.editor.active, Some(tabs[0].1));
    assert!(app.motion.sidebar_pill.get().animating());
    assert_eq!(tabs, app.panels.sidebar.navigation.open_tabs);
    app.config.ui_animations = Some(false);
    press(&mut app, tabs[1].0);
    paint(&mut app);
    assert_eq!(app.editor.active, Some(tabs[1].1));
    assert!(!app.motion.sidebar_pill.get().animating());
}

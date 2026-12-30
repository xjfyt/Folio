//! 目录工具多选扩展测试。

use super::*;

#[test]
fn document_caption_tracks_unsaved_changes_and_keeps_the_file_extension() {
    let mut app = blank_app(false);
    assert_eq!(app.document_caption().1, crate::layout::product_name());
    app.editor.new_untitled_note();
    let product = crate::layout::product_name();
    assert_eq!(app.document_caption(), (String::new(), product.to_owned()));
    app.run_source_edit(folio_editor::Command::Insert("Example".into()));
    assert_eq!(
        app.document_caption().0,
        folio_i18n::t!("document-untitled")
    );
    assert_eq!(app.document_caption().1, format!(" • - {product}"));
    app.editor.active_mut().unwrap().path = Some("example.md".into());
    assert_eq!(app.document_caption().0, "example.md");
}

#[cfg(windows)]
#[test]
fn windows_document_title_leaves_the_menu_and_editor_clickable() {
    let mut app = blank_app(false);
    app.panels.sidebar.legacy_chrome = false;
    app.window.app_menu = true;
    app.window.controls = true;
    app.config.ui_layout_preset = Some(folio_config::LayoutPreset::Workbench);
    app.config.ui_tab_bar_mode = Some(folio_config::TabBarMode::MultiOnly);
    app.editor.new_untitled_note();
    paint(&mut app);
    let bar = app.layout.top_bar;
    assert_eq!(bar, Rect::new(0.0, 0.0, app.layout.window.w, 32.0));
    assert_eq!(app.layout.menu_bar.y, bar.bottom());
    assert_eq!(app.layout.editor.y, app.layout.menu_bar.bottom());
    assert_eq!(app.layout.sidebar.y, app.layout.menu_bar.bottom());
    assert_eq!(app.layout.controls.right(), bar.right());
    assert_eq!(app.window_hit_test().caption_height, bar.h * app.zoom());
    assert!(app.over_title_bar(100.0, 16.0));
    assert!(app.title_bar_double_click_zooms(100.0));
    assert!(!app.over_title_bar(10.0, bar.bottom() + 1.0));
    for (rect, control) in app.window_control_rects() {
        let x = rect.x + rect.w * 0.5;
        assert_eq!((rect.w, rect.h), (46.0, bar.h));
        assert_eq!(app.window_control_at(x, 16.0), Some(control));
        assert!(!app.title_bar_double_click_zooms(x));
    }

    assert!(!app.tab_strip_shown());
    assert_eq!(app.layout.view_header, Rect::default());
    assert_eq!(app.layout.doc_actions, Rect::default());
    assert_eq!(app.layout.card, Rect::default());
    assert_eq!(app.tabs.new_tab, Rect::default());
    assert!(app.hits.tabs.is_empty());
    assert_eq!(app.hits.workspace_history, [Rect::default(); 2]);
    assert!(app.menu_mnemonic("v"));
    app.run_menu_command(MenuCommand::ToggleMenuBar);
    paint(&mut app);
    assert_eq!(app.layout.editor.y, bar.bottom());
    assert!(app.layout.app_menu_button.w > 0.0);
    assert!(!app.over_title_bar(100.0, bar.bottom() + 1.0));

    app.editor.new_untitled_note();
    paint(&mut app);
    assert_eq!(app.editor.tab_count(), 2);
    assert!(app.tab_strip_shown());
    assert_eq!(app.hits.tabs.len(), 2);
}

#[test]
fn horizontal_menu_switches_sections_and_round_trips_to_compact_mode() {
    use crate::app::desktop_menu::spec::MenuSection;
    use winit::keyboard::{Key, NamedKey};

    let mut app = blank_app(false);
    app.window.app_menu = true;
    app.window.controls = true;
    app.new_file();
    paint(&mut app);
    let bar = app.layout.menu_bar;
    assert!(bar.h > 0.0 && bar.y >= app.layout.top_bar.bottom());
    assert!(app.layout.editor.y >= bar.bottom());
    assert!(app.layout.sidebar.y >= bar.bottom());
    assert_eq!(app.layout.app_menu_button.w, 0.0);
    assert_eq!(app.hits.menu_sections.len(), MenuSection::ALL.len());
    let first = app.hits.menu_sections[0].0;
    let second = app.hits.menu_sections[1].0;
    app.on_mouse_move(first.x + 10.0, first.y + 10.0);
    app.on_mouse_down(MouseButton::Left);
    app.on_mouse_up(MouseButton::Left);
    assert_eq!(
        app.overlays.menu_button,
        Some(MenuButton::MenuSection(MenuSection::File))
    );
    assert!(menu_commands(&app).contains(&(
        MenuCommand::DesktopAction(crate::keymap::Action::NewFile),
        true
    )));
    app.on_mouse_move(second.x + 10.0, second.y + 10.0);
    assert_eq!(
        app.overlays.menu_button,
        Some(MenuButton::MenuSection(MenuSection::Edit))
    );
    app.popup_logical_key(&Key::Named(NamedKey::ArrowRight));
    assert_eq!(
        app.overlays.menu_button,
        Some(MenuButton::MenuSection(MenuSection::Paragraph))
    );
    assert!(app.menu_mnemonic("v"));
    assert!(app.menu_checked(MenuCommand::ToggleMenuBar));
    app.run_menu_command(MenuCommand::ToggleMenuBar);
    paint(&mut app);
    assert_eq!(app.config.ui_menu_bar, Some(false));
    assert_eq!(app.layout.menu_bar.h, 0.0);
    assert!(app.layout.app_menu_button.w > 0.0);
    assert!(app.hits.menu_sections.is_empty());
    app.toggle_app_menu();
    assert_eq!(app.overlays.menu_button, Some(MenuButton::AppMenu));
    assert!(!app.menu_checked(MenuCommand::ToggleMenuBar));
    app.run_menu_command(MenuCommand::ToggleMenuBar);
    paint(&mut app);
    assert_eq!(app.config.ui_menu_bar, Some(true));
    assert_eq!(app.layout.menu_bar, bar);
}

#[test]
fn hidden_menu_button_preference_remains_accessible_by_alt() {
    let mut app = blank_app(true);
    app.window.app_menu = true;
    app.config.ui_menu_button = Some(false);
    paint(&mut app);
    assert!(app.layout.menu_bar.h > 0.0);
    app.config.ui_menu_bar = Some(false);
    paint(&mut app);
    assert_eq!(app.layout.menu_bar.h, 0.0);
    assert_eq!(app.layout.app_menu_button.w, 0.0);
    app.toggle_app_menu();
    assert!(menu_commands(&app).contains(&(MenuCommand::ToggleMenuBar, true)));
}

#[test]
fn tree_tools_created_order_dir_hover_actions_non_active_export_and_merge_notes() {
    use crate::app::TreeRowAction;
    use crate::app::export::ExportFormat;

    let dir = sample_folder("tree-batch3b");
    let root = folio_config::files::canonicalize(&dir).unwrap();
    std::fs::create_dir_all(root.join("notes")).unwrap();
    let first = root.join("notes/first.md");
    let second = root.join("notes/second.md");
    std::fs::write(&first, "---\ntitle: First\n---\n\nFirst body.\n").unwrap();
    std::fs::write(
        &second,
        "---\ntitle: Second\n---\n\n# Second Heading\n\nSecond body.\n",
    )
    .unwrap();

    let mut app = blank_app(false);
    app.panels.sidebar.legacy_chrome = false;
    App::apply_preview_state(&mut app.editor, &app.state);
    app.open_folder_now(&root);
    app.open_path(&first);
    paint(&mut app);

    // 1. TreeTools 支持 CreatedDesc 排序并显示勾选状态。
    app.open_context_menu(MenuTarget::TreeTools, (10.0, 40.0));
    let tools = &app.overlays.context_menu.as_ref().unwrap().entries;
    assert!(crate::app::input::context_menu::MenuEntry::offers(
        tools,
        MenuCommand::TreeCreatedOrder
    ));
    app.run_menu_command(MenuCommand::TreeCreatedOrder);
    assert!(app.menu_checked(MenuCommand::TreeCreatedOrder));
    assert!(app.panels.sidebar.sort_by_created);
    paint(&mut app);

    // 2. 右键非当前打开的笔记同样启用「导出 ▸」。
    let entries = app.tree_menu_entries(Some(&second));
    let has_export = |format| {
        entries.iter().any(|entry| match entry {
            crate::app::input::context_menu::MenuEntry::Submenu(_, _, items) => {
                crate::app::input::context_menu::MenuEntry::offers(
                    items,
                    MenuCommand::TreeExport(format),
                )
            }
            _ => false,
        })
    };
    assert!(
        has_export(ExportFormat::Pdf) && has_export(ExportFormat::Docx),
        "non-active note should offer Export submenu"
    );

    // 3. 悬停目录行出现 `+` / `…` 按钮，鼠标移到按钮上时不闪烁消失。
    let folder_row = row_of(&app, "notes");
    if !app.editor.workspace.as_ref().unwrap().rows()[folder_row].expanded {
        app.set_dir_expanded(folder_row, Some(true));
        paint(&mut app);
    }
    let center = tree_row_center(&app, folder_row);
    app.on_mouse_move(center.0, center.1);
    settle_hover(&mut app);
    paint(&mut app);
    let plus = app
        .hits
        .tree_row_actions
        .iter()
        .find(|&&(_, r, a)| r == folder_row && a == TreeRowAction::NewNote)
        .expect("hovered dir row should expose + button")
        .0;
    app.on_mouse_move(plus.x + plus.w * 0.5, plus.y + plus.h * 0.5);
    assert_eq!(
        app.pointer.hover,
        Hover::TreeRowAction(folder_row, TreeRowAction::NewNote)
    );
    paint(&mut app);
    assert!(!app.hits.tree_row_actions.is_empty());

    // 4. 多选合并两篇笔记（切换回名称升序，保留第一篇属性，剔除后续属性并自动打开合并结果）。
    app.open_context_menu(MenuTarget::TreeTools, (10.0, 40.0));
    app.run_menu_command(MenuCommand::NotebookNameOrder(false));
    paint(&mut app);
    let r1 = row_of(&app, "first.md");
    let r2 = row_of(&app, "second.md");
    {
        let ws = app.editor.workspace.as_mut().unwrap();
        ws.select(Some(r1));
        ws.select_range(r2);
    }
    let multi_menu = app.tree_menu_entries(Some(&second));
    assert!(crate::app::input::context_menu::MenuEntry::offers(
        &multi_menu,
        MenuCommand::TreeMergeNotes
    ));
    app.run_tree_command(MenuCommand::TreeMergeNotes, Some(second.clone()));
    let merged_doc = app.editor.active().unwrap();
    let merged_path = merged_doc.path.as_deref().unwrap().to_path_buf();
    assert_ne!(merged_path, first);
    assert_ne!(merged_path, second);
    assert!(first.is_file() && second.is_file());
    let merged_text = merged_doc.text().rope().unwrap().to_string();
    assert!(
        merged_text.starts_with("---\ntitle: First\n---"),
        "{merged_text:?}"
    );
    assert!(!merged_text.contains("title: Second"), "{merged_text:?}");
    assert!(
        merged_text.contains("# first\n\nFirst body.\n\n---\n\n# Second Heading\n\nSecond body."),
        "{merged_text:?}"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn moving_menu_highlight_reuses_only_a_still_backdrop() {
    use winit::keyboard::{Key, NamedKey};

    let mut app = blank_app(false);
    app.window.app_menu = true;
    app.config.ui_animations = Some(false);
    app.new_file();
    paint(&mut app);
    app.config.ui_animations = Some(true);
    app.toggle_app_menu();
    for _ in 0..2 {
        assert!(app.popup_logical_key(&Key::Named(NamedKey::ArrowDown)));
        paint_once(&mut app);
    }
    assert!(app.motion.popup_pill.get().animating());
    let reuses = app.frame.backdrop.reuses();
    paint_once(&mut app);
    assert_eq!(app.frame.backdrop.reuses(), reuses + 1);
    app.request_redraw();
    paint_once(&mut app);
    assert_eq!(app.frame.backdrop.reuses(), reuses + 1);
    assert!(app.frame.backdrop.is_valid());

    // 菜单覆盖正在移动的搜索选区时，选区属于底图。模拟系统刷新直接驱动重绘。
    let pill = app.motion.picker_pill.get_mut();
    pill.step(1, 0.0, 28.0, true);
    pill.step(1, 28.0, 28.0, true);
    assert!(app.backdrop_animating());
    paint_once(&mut app);
    assert!(!app.frame.backdrop.is_valid());
    assert_eq!(app.frame.backdrop.reuses(), reuses + 1);
}

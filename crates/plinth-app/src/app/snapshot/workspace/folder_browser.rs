use super::*;

#[test]
fn opening_a_folder_expands_children_in_place_without_mounting_it() {
    let base = sample_folder("document-browser");
    let root = base.join("notes");
    std::fs::create_dir_all(root.join("sub")).unwrap();
    std::fs::write(root.join("sub/nested.md"), "# Nested").unwrap();
    std::fs::write(root.join("sample.md"), "# Sample").unwrap();
    std::fs::write(root.join(".hidden.md"), "# Hidden").unwrap();
    std::fs::write(root.join("ignored.md"), "# Ignored").unwrap();
    std::fs::write(root.join("other.txt"), "Other").unwrap();
    let root = plinth_config::files::canonicalize(root).unwrap();
    let mut app = blank_app(false);
    app.panels.sidebar.legacy_chrome = false;
    app.config.files_visibility = Some(plinth_config::FileTreeVisibility::Custom);
    app.config.files_exclude = vec!["ignored.md".to_owned()];
    app.open_path(&root);
    app.panels.sidebar.motion = None;
    paint(&mut app);
    assert!(app.editor.root().is_none());
    assert!(app.editor.active().is_some());
    assert!(app.workspaces.workspaces.is_empty());
    let folder = app.panels.sidebar.browser.as_ref().unwrap();
    assert_eq!(folder.entries.len(), 2);
    assert_eq!(folder.entries[0].path, root.join("sub"));
    assert_eq!(folder.entries[1].path, root.join("sample.md"));

    app.config.files_show_hidden = Some(true);
    app.set_files_visibility(plinth_config::FileTreeVisibility::All);
    assert_eq!(
        app.panels.sidebar.browser.as_ref().unwrap().entries.len(),
        5
    );
    app.config.files_show_hidden = Some(false);
    app.set_files_visibility(plinth_config::FileTreeVisibility::Custom);
    assert_eq!(
        app.panels.sidebar.browser.as_ref().unwrap().entries.len(),
        2
    );
    paint(&mut app);

    let row = app.tree_rows().row(0).0;
    press(&mut app, row);
    let folder = app.panels.sidebar.browser.as_ref().unwrap();
    assert_eq!(folder.path, root);
    assert_eq!(folder.entries.len(), 3);
    assert_eq!(folder.entries[0].path, root.join("sub"));
    assert!(folder.entries[0].expanded);
    assert_eq!(folder.entries[1].path, root.join("sub/nested.md"));
    assert_eq!(folder.entries[1].depth, 1);
    assert_eq!(folder.entries[2].path, root.join("sample.md"));
    let row = app.tree_rows().row(1).0;
    press(&mut app, row);
    assert_eq!(
        app.editor.active().unwrap().path,
        Some(root.join("sub/nested.md"))
    );
    assert!(app.panels.sidebar.browser.as_ref().unwrap().entries[0].expanded);
    let row = app.tree_rows().row(0).0;
    press(&mut app, row);
    let folder = app.panels.sidebar.browser.as_ref().unwrap();
    assert_eq!(folder.entries.len(), 2);
    assert!(!folder.entries[0].expanded);
    assert_eq!(
        app.editor.active().unwrap().path,
        Some(root.join("sub/nested.md"))
    );
    let row = app.tree_rows().row(1).0;
    press(&mut app, row);
    assert_eq!(
        app.editor.active().unwrap().path,
        Some(root.join("sample.md"))
    );
    assert!(app.editor.workspace.is_none());
    let close = app.panels.sidebar.navigation.close_folder;
    press(&mut app, close);
    assert!(app.panels.sidebar.browser.is_none());
    assert_eq!(
        app.editor.active().unwrap().path,
        Some(root.join("sample.md"))
    );
    assert_eq!(app.panels.sidebar.navigation.open_tabs.len(), 2);
    app.open_path(&root);
    let other = base.join("other.md");
    std::fs::write(&other, "# Other").unwrap();
    app.open_path(&other);
    paint(&mut app);
    assert!(app.panels.sidebar.browser.is_none());
    assert_eq!(app.panels.sidebar.navigation.open_tabs.len(), 3);
    assert!(app.workspaces.workspaces.is_empty());
}

#[test]
fn parent_navigation_changes_the_root_without_mounting_the_folder() {
    let root = sample_folder("browser-parent").join("notes");
    std::fs::create_dir_all(root.join("child")).unwrap();
    let root = plinth_config::files::canonicalize(root).unwrap();
    let mut app = blank_app(false);
    app.panels.sidebar.legacy_chrome = false;
    assert!(app.browse_folder(root.join("child")));
    app.panels.sidebar.motion = None;
    paint(&mut app);
    let up = app.panels.sidebar.navigation.parent_folder;
    press(&mut app, up);
    let folder = app.panels.sidebar.browser.as_ref().unwrap();
    assert_eq!(folder.path, root);
    assert_eq!(folder.entries.len(), 1);
    assert_eq!(folder.entries[0].path, root.join("child"));
    assert!(!folder.entries[0].expanded);
    assert!(app.editor.workspace.is_none());
}

#[test]
fn folder_refresh_preserves_independent_expansions_and_root_relative_filters() {
    let root = sample_folder("browser-branches").join("notes");
    std::fs::create_dir_all(root.join("a/deep")).unwrap();
    std::fs::create_dir_all(root.join("b")).unwrap();
    std::fs::write(root.join("a/deep/ignore.md"), "# Excluded").unwrap();
    std::fs::write(root.join("b/ignore.md"), "# Visible").unwrap();
    let root = plinth_config::files::canonicalize(root).unwrap();
    let mut app = blank_app(false);
    app.panels.sidebar.legacy_chrome = false;
    app.config.files_visibility = Some(plinth_config::FileTreeVisibility::Custom);
    app.config.files_exclude = vec!["a/deep/ignore.md".to_owned()];
    assert!(app.browse_folder(root.clone()));
    app.panels.sidebar.motion = None;
    paint(&mut app);
    let click_row = |app: &mut App, i| {
        let row = app.tree_rows().row(i).0;
        press(app, row);
    };
    click_row(&mut app, 1); // b
    click_row(&mut app, 0); // a
    std::fs::write(root.join("a/deep/new.md"), "# New").unwrap();
    click_row(&mut app, 1); // a/deep
    let rows = |app: &App| {
        app.panels
            .sidebar
            .browser
            .as_ref()
            .unwrap()
            .entries
            .iter()
            .map(|e| {
                (
                    e.path.strip_prefix(&root).unwrap().to_owned(),
                    e.depth,
                    e.expanded,
                )
            })
            .collect::<Vec<_>>()
    };
    let mut expected = vec![
        (PathBuf::from("a"), 0, true),
        (PathBuf::from("a/deep"), 1, true),
        (PathBuf::from("a/deep/new.md"), 2, false),
        (PathBuf::from("b"), 0, true),
        (PathBuf::from("b/ignore.md"), 1, false),
    ];
    assert_eq!(rows(&app), expected);
    std::fs::write(root.join("a/deep/first.md"), "# First").unwrap();
    let refresh = app.panels.sidebar.navigation.refresh_folder;
    press(&mut app, refresh);
    expected.insert(2, (PathBuf::from("a/deep/first.md"), 2, false));
    assert_eq!(rows(&app), expected);
    app.set_files_visibility(plinth_config::FileTreeVisibility::All);
    expected.insert(3, (PathBuf::from("a/deep/ignore.md"), 2, false));
    assert_eq!(rows(&app), expected);
    click_row(&mut app, 0);
    expected.drain(1..5);
    expected[0].2 = false;
    assert_eq!(rows(&app), expected);
    assert!(app.editor.workspace.is_none());
}

#[test]
fn refreshing_retains_tree_scroll_and_collapsing_clamps_it_to_visible_rows() {
    let root = sample_folder("browser-scroll").join("notes");
    std::fs::create_dir_all(root.join("a")).unwrap();
    std::fs::create_dir_all(root.join("b")).unwrap();
    for i in 0..80 {
        std::fs::write(root.join(format!("b/{i}.md")), "# Note").unwrap();
    }
    let mut app = blank_app(false);
    app.panels.sidebar.legacy_chrome = false;
    assert!(app.browse_folder(root));
    app.panels.sidebar.motion = None;
    paint(&mut app);
    let row = app.tree_rows().row(1).0;
    press(&mut app, row);
    let offset = app.tree_row_height();
    app.panels.tree.scroll = offset;
    app.refresh_browser_filters();
    assert_eq!(app.panels.tree.scroll, offset);
    let row = app.tree_rows().row(1).0;
    press(&mut app, row);
    assert_eq!(
        app.panels.sidebar.browser.as_ref().unwrap().entries.len(),
        2
    );
    assert_eq!(app.panels.tree.scroll, 0.0);
}

#[test]
fn stale_nested_directory_click_preserves_open_document_and_visible_branch() {
    let root = sample_folder("browser-replaced").join("notes");
    std::fs::create_dir_all(root.join("a/child")).unwrap();
    std::fs::write(root.join("note.md"), "# Original").unwrap();
    let root = plinth_config::files::canonicalize(root).unwrap();
    let mut app = blank_app(false);
    app.panels.sidebar.legacy_chrome = false;
    app.open_path(&root.join("note.md"));
    let id = app.editor.active().unwrap().id;
    assert!(app.browse_folder(root.clone()));
    app.panels.sidebar.motion = None;
    paint(&mut app);
    let row = app.tree_rows().row(0).0;
    press(&mut app, row);
    std::fs::rename(root.join("a/child"), root.join("a/moved")).unwrap();
    std::fs::write(root.join("a/child"), "Replacement").unwrap();
    let row = app.tree_rows().row(1).0;
    press(&mut app, row);
    assert_eq!(
        app.notice.text.as_deref(),
        Some(plinth_i18n::t!("browser-entry-changed"))
    );
    let folder = app.panels.sidebar.browser.as_ref().unwrap();
    assert_eq!(folder.path, root);
    assert!(folder.entries[0].expanded);
    assert_eq!(folder.entries[1].path, root.join("a/child"));
    assert!(!folder.entries[1].expanded);
    assert_eq!(app.editor.active().unwrap().id, id);
    assert_eq!(std::fs::read(root.join("note.md")).unwrap(), b"# Original");
    assert_eq!(std::fs::read(root.join("a/child")).unwrap(), b"Replacement");
}

#[cfg(unix)]
#[test]
fn refresh_does_not_follow_a_replaced_browser_root() {
    let base = sample_folder("browser-root-symlink");
    let root = base.join("notes");
    let outside = base.join("outside");
    std::fs::create_dir(&root).unwrap();
    std::fs::create_dir(&outside).unwrap();
    std::fs::write(root.join("old.md"), "# Original").unwrap();
    std::fs::write(outside.join("other.md"), "# Other").unwrap();
    let root = plinth_config::files::canonicalize(root).unwrap();
    let mut app = blank_app(false);
    app.panels.sidebar.legacy_chrome = false;
    assert!(app.browse_folder(root.clone()));
    std::fs::rename(&root, base.join("moved")).unwrap();
    std::os::unix::fs::symlink(&outside, &root).unwrap();
    app.refresh_browser_filters();
    assert!(app.notice.text.is_some());
    let folder = app.panels.sidebar.browser.as_ref().unwrap();
    assert_eq!(folder.path, root);
    assert_eq!(folder.entries.len(), 1);
    assert_eq!(folder.entries[0].path, root.join("old.md"));
    assert_eq!(std::fs::read(outside.join("other.md")).unwrap(), b"# Other");
}

#[test]
fn failed_folder_changes_preserve_the_previous_listing_and_current_document() {
    let base = sample_folder("document-browser-error");
    let root = plinth_config::files::canonicalize(&base).unwrap();
    let mut app = blank_app(false);
    app.panels.sidebar.legacy_chrome = false;
    assert!(app.browse_folder(root.clone()));
    let draft = app.editor.active().unwrap().id;
    assert!(!app.browse_folder(root.join("missing")));
    assert!(app.notice.text.is_some());
    assert_eq!(app.panels.sidebar.browser.as_ref().unwrap().path, root);
    assert_eq!(app.editor.active().unwrap().id, draft);
    assert!(app.editor.root().is_none());
}

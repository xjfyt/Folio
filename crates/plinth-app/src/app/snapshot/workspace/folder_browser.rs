use super::*;

#[test]
fn opening_a_folder_browses_only_the_selected_level_without_mounting_it() {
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
    assert_eq!(folder.path, root.join("sub"));
    assert_eq!(folder.entries[0].path, root.join("sub/nested.md"));
    let up = app.panels.sidebar.navigation.parent_folder;
    press(&mut app, up);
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
    assert_eq!(app.panels.sidebar.navigation.open_tabs.len(), 1);
    app.open_path(&root);
    let other = base.join("other.md");
    std::fs::write(&other, "# Other").unwrap();
    app.open_path(&other);
    paint(&mut app);
    assert!(app.panels.sidebar.browser.is_none());
    assert_eq!(app.panels.sidebar.navigation.open_tabs.len(), 2);
    assert!(app.workspaces.workspaces.is_empty());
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

use super::*;
use plinth_config::{Session, StartupBehavior, State, Tab};

#[test]
fn document_open_reuses_an_untouched_page_and_keeps_files_and_drafts() {
    let dir = plinth_config::files::canonicalize(search_folder("document-open")).unwrap();
    let first = dir.join("第一篇.md");
    let second = dir.join("第二篇.md");
    std::fs::write(&first, "# One\n").unwrap();
    std::fs::write(&second, "# Two\n").unwrap();
    let mut app = blank_app(false);
    app.panels.sidebar.legacy_chrome = false;
    app.config.auto_save = Some(plinth_config::AutoSave::Off);
    app.ensure_default_home_tab();
    let page = app.editor.active().unwrap().id;
    app.new_tab();
    app.new_file();
    assert_eq!(app.editor.tab_count(), 1);
    assert_eq!(app.editor.active().unwrap().id, page);
    assert!(app.live_caret_shown());

    for file in [&first, &second, &first] {
        app.on_picked(crate::app::Pick::Open, Some(file.clone()));
        assert_eq!(app.editor.active().unwrap().path.as_ref(), Some(file));
    }
    assert_eq!(app.editor.tab_count(), 2);
    app.new_file();
    let draft = app.editor.active().unwrap().id;
    app.activate_tab(0);
    app.new_tab();
    assert_eq!(app.editor.active().unwrap().id, draft);
    app.run(Command::Insert("草稿".into()));
    app.finish_live_edit();
    app.new_tab();
    app.new_tab();
    assert_eq!(app.editor.tab_count(), 4);
    app.open_path(&second);
    assert_eq!(app.editor.tab_count(), 3);
    let doc = app.editor.document(draft).unwrap();
    assert!(doc.is_dirty());
    assert_eq!(doc.text_range(0, usize::MAX).as_deref(), Some("草稿"));
    assert!(app.editor.workspace.is_none() && app.panels.sidebar.browser.is_none());
    assert_eq!(std::fs::read(&first).unwrap(), b"# One\n");
    assert_eq!(std::fs::read(&second).unwrap(), b"# Two\n");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn external_files_and_drops_fill_a_fresh_window_without_mounting_a_folder() {
    let dir = plinth_config::files::canonicalize(search_folder("document-batch")).unwrap();
    let paths = [dir.join("one.md"), dir.join("two.md")];
    for path in &paths {
        std::fs::write(path, "# Test\n").unwrap();
    }
    for drop_files in [false, true] {
        let mut app = blank_app(false);
        app.panels.sidebar.legacy_chrome = false;
        app.state.register_notebook(&dir);
        app.state.recent = vec![dir.clone()];
        app.ensure_default_home_tab();
        app.relayout();
        if drop_files {
            let rect = app.layout.editor;
            for path in &paths {
                app.hover_file(path);
            }
            for path in &paths {
                app.drop_file_at(path, rect.right() - 16.0, rect.y + rect.h * 0.5);
            }
        } else {
            let targets = paths.each_ref().map(|path| crate::cli::Target {
                path: path.clone(),
                line: None,
                col: None,
            });
            app.open_files(&targets);
        }
        assert_eq!(app.editor.tab_count(), 2);
        assert!(!app.editor.panes.is_split());
        assert!(app.editor.workspace.is_none() && app.panels.sidebar.browser.is_none());
        for (doc, path) in app.editor.tabs().iter().zip(&paths) {
            assert_eq!(doc.path.as_ref(), Some(path));
        }
        app.open_recent_files();
        assert_eq!(app.overlays.picker.hits, [0, 1]);
        assert_eq!(
            app.recent_entry(0),
            Some(crate::app::Recent::File(paths[1].as_path()))
        );
        assert_eq!(
            app.recent_entry(1),
            Some(crate::app::Recent::File(paths[0].as_path()))
        );
        assert!(app.recent_entry(2).is_none());
        app.forget_picker_folder(0);
        assert_eq!(app.state.recent_files, [paths[0].clone()]);
        assert_eq!(app.state.recent, std::slice::from_ref(&dir));
        app.close_picker();
        app.open_picker();
        assert_eq!(
            app.overlays.picker.locations,
            [crate::app::Recent::File(paths[0].clone())]
        );
    }
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn startup_creates_an_editable_document_even_with_legacy_state() {
    let base = search_folder("document-startup");
    let dir = plinth_config::files::canonicalize(&base).unwrap();
    let note = dir.join("saved.md");
    std::fs::write(&note, "# Saved\n").unwrap();
    let mut state = State::default();
    state.register_notebook(&dir);
    state.last = Some(dir.clone());
    state.others.push(dir.clone());
    state.folderless_session = Some(Session {
        tabs: vec![Tab::File(note.clone())],
        readonly_all: true,
        ..Session::default()
    });
    state.set_session(Session {
        folder: dir.clone(),
        tabs: vec![Tab::File(note.clone())],
        active: Some(0),
        ..Session::default()
    });
    for mode in [
        None,
        Some(StartupBehavior::RestoreFilesAndFolders),
        Some(StartupBehavior::RestoreFolders),
        Some(StartupBehavior::StartPage),
    ] {
        let mut app = blank_app(false);
        app.panels.sidebar.legacy_chrome = false;
        app.config.startup_behavior = mode;
        app.config.default_file_location = Some(dir.display().to_string());
        let (problems, _) = crate::open_launch_targets(
            &mut app.editor,
            &crate::cli::Args::default(),
            &app.config,
            &state,
            None,
        );
        assert!(problems.is_empty());
        app.ensure_default_home_tab();
        app.relayout();
        assert!(app.editor.workspace.is_none());
        assert_eq!(app.editor.documents.len(), 1);
        let doc = app.editor.active().unwrap();
        assert!(doc.path.is_none() && doc.reading.is_none() && !doc.is_dirty());
        assert_eq!(doc.text().end_pos(), 0);
        assert!(app.markdown_live());
        assert!(app.live_caret_shown());
        app.panels.sidebar.visible = true;
        app.close_tab(0);
        assert!(app.sidebar_open() && app.markdown_live());
        assert_eq!(app.editor.tab_count(), 1);
        app.run(Command::Insert("中文".into()));
        assert_eq!(
            app.editor
                .active()
                .unwrap()
                .text_range(0, usize::MAX)
                .as_deref(),
            Some("中文")
        );
        app.new_tab();
        assert_eq!(app.editor.tab_count(), 2);
        assert!(app.markdown_live());
        assert_eq!(app.editor.active().unwrap().text().end_pos(), 0);
    }
    assert!(!dir.join("Welcome.md").exists());
    assert!(!dir.join(".plinth").exists());
    assert_eq!(std::fs::read(&note).unwrap(), b"# Saved\n");

    let mut editor = Editor::default();
    let args =
        crate::cli::parse([dir.clone().into_os_string(), note.clone().into_os_string()]).unwrap();
    let (problems, _) =
        crate::open_launch_targets(&mut editor, &args, &Config::default(), &state, None);
    assert!(problems.is_empty());
    assert!(editor.root().is_none());
    assert_eq!(editor.documents.len(), 1);
    assert_eq!(editor.active().unwrap().path.as_ref(), Some(&note));
    let _ = std::fs::remove_dir_all(base);
}

#[test]
fn startup_recovers_only_unsaved_changes() {
    let dir = search_folder("document-startup-draft");
    let saved = dir.join("saved.md");
    let backup = dir.join("backups");
    std::fs::write(&saved, "# Original\n").unwrap();
    let mut app = blank_app(false);
    app.backup.root = Some(backup.clone());
    app.config.auto_save = Some(plinth_config::AutoSave::Off);
    app.open_path(&saved);
    app.new_file();
    app.run(Command::Insert("待恢复".into()));
    app.finish_live_edit();
    app.request_quit();
    app.save_session();
    let state = app.state.clone();
    drop(app);

    let mut editor = Editor::default();
    let (problems, restored) = crate::open_launch_targets(
        &mut editor,
        &crate::cli::Args::default(),
        &Config::default(),
        &state,
        Some(&backup),
    );
    assert!(problems.is_empty());
    assert!(editor.root().is_none());
    assert_eq!(editor.documents.len(), 1);
    let doc = editor.active().unwrap();
    assert!(doc.path.is_none() && doc.is_dirty());
    assert_eq!(doc.text_range(0, usize::MAX).as_deref(), Some("待恢复"));
    assert_eq!(std::fs::read(&saved).unwrap(), b"# Original\n");
    drop(restored);
    let _ = std::fs::remove_dir_all(dir);
}

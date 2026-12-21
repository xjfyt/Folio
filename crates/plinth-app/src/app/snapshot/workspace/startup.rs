use super::*;
use plinth_config::{Session, StartupBehavior, State, Tab};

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

//! 单进程多窗口（`crate::folio`）的测试：关闭单个窗口、⌘Q 退出全部、切换到开着目录的窗口、
//! 窗口之间同步设置与被剪切的文件。
//!
//! 测试没有事件循环，每步之后手动执行一次应用层收尾
//! （`settle_for_test`）。

use super::*;
use crate::folio::{Folio, Request};

/// 两个窗口：第一个开着 `name` 目录里的 `src/main.rs`，第二个在开始页。
fn two_windows(
    name: &str,
) -> (
    Folio,
    crate::folio::WindowKey,
    crate::folio::WindowKey,
    PathBuf,
) {
    let dir = search_folder(name);
    let mut folio = Folio::new(None, None);
    let a = folio.add_detached(app_with(&dir.join("src/main.rs"), false));
    let b = folio.add_detached(blank_app(false));
    (folio, a, b, dir)
}

#[test]
fn closing_one_of_two_windows_drops_it_and_the_last_one_stays_hidden() {
    let (mut folio, a, b, dir) = two_windows("windows-close");
    folio.app(b).request_close_window();
    assert!(folio.app(b).window.hidden);
    folio.settle_for_test();
    assert_eq!(folio.keys(), [a], "还有别的窗口时关掉的窗口去掉");

    // 最后一个窗口：macOS 上关闭时保留（点击程序坞图标会带着开始页回来），不退出；其他系统上
    // 关闭最后一个窗口就是退出。
    folio.app(a).request_close_window();
    let (_, exit) = folio.settle_for_test();
    assert_eq!(folio.keys(), [a]);
    if cfg!(target_os = "macos") {
        assert!(folio.app(a).window.hidden && !exit);
    } else {
        assert!(folio.app(a).closing.quit_requested);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn closing_a_window_without_a_folder_asks_about_unsaved_files() {
    let (mut folio, a, b, dir) = two_windows("windows-close-untitled");
    let root = super::workspace::session::backup_root("windows-close-untitled");
    for key in [a, b] {
        folio.app(key).backup.root = Some(root.clone());
    }
    // 没开目录的窗口中有未保存的笔记：备份没有之后恢复的时机，关闭前必须询问。
    folio.app(b).new_file();
    folio.app(b).run(Command::Insert("笔记".into()));
    folio.app(b).request_close_window();
    assert!(folio.app(b).closing.prompt.is_some() && !folio.app(b).window.hidden);
    folio.app(b).answer_save_prompt(SaveChoice::Cancel);
    folio.settle_for_test();
    assert_eq!(folio.keys(), [a, b], "取消了就留着");

    // 开着目录的窗口仍然不询问：内容写入备份，以后打开该目录时恢复。
    folio.app(a).run(Command::Insert("// 还没存\n".into()));
    folio.app(a).request_close_window();
    assert!(folio.app(a).closing.prompt.is_none() && folio.app(a).window.hidden);
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn cancelling_in_one_window_calls_the_whole_quit_off() {
    let (mut folio, a, b, dir) = two_windows("windows-quit-cancel");
    // 第二个窗口有不能热退出的修改：退出时要问。
    folio.app(b).config.hot_exit = Some(false);
    folio.app(b).new_file();
    folio.app(b).run(Command::Insert("x".into()));
    folio.set_active(b);

    folio.app(a).request_quit();
    let (_, exit) = folio.settle_for_test();
    assert!(
        !exit && folio.app(b).closing.prompt.is_some(),
        "第二个窗口在问"
    );
    assert!(folio.app(a).closing.quit_requested);

    folio.app(b).answer_save_prompt(SaveChoice::Cancel);
    let (_, exit) = folio.settle_for_test();
    assert!(!exit);
    assert!(
        !folio.app(a).closing.quit_requested,
        "取消了：已经同意退出的窗口照常开着"
    );
    assert!(!folio.app(b).closing.quit_requested);

    // 再退一次，这次不保存：都退了。
    folio.app(a).request_quit();
    folio.settle_for_test();
    folio.app(b).answer_save_prompt(SaveChoice::Discard);
    let (_, exit) = folio.settle_for_test();
    assert!(exit);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn opening_a_folder_that_another_window_has_open_switches_to_that_window() {
    let (mut folio, a, b, dir) = two_windows("windows-focus");
    // 目录切换的互斥只适用于已挂载目录的旧会话。普通浏览不会占用目录。
    folio
        .app(b)
        .open_folder_now(&sample_folder("windows-focus-b"));
    let original = folio.app(b).editor.root().unwrap().to_owned();
    // 第一个窗口开着的是 `src`（打开文件时以它所在的目录为项目）。
    folio.app(b).switch_folder(&dir.join("src"));
    let (requests, _) = folio.settle_for_test();
    assert_eq!(requests, [Request::Focus(a)]);
    assert_eq!(folio.app(b).editor.root(), Some(original.as_path()));

    // 提示框里选了切过去（移除开在另一个窗口里的工作树时）：同样只切过去；那个窗口已经关了时
    // 什么也不做。
    let src = folio_config::files::canonicalize(dir.join("src")).unwrap();
    assert!(folio.app(b).focus_window_with(&src));
    let (requests, _) = folio.settle_for_test();
    assert_eq!(requests, [Request::Focus(a)]);
    let unrelated = search_folder("windows-focus-unrelated");
    let unrelated = folio_config::files::canonicalize(&unrelated).unwrap();
    assert!(!folio.app(b).focus_window_with(&unrelated));
    let (requests, _) = folio.settle_for_test();
    assert!(requests.is_empty());
    let _ = std::fs::remove_dir_all(&unrelated);

    // 新建窗口的请求交给应用层。
    folio.app(b).run_action(crate::keymap::Action::NewWindow);
    let (requests, _) = folio.settle_for_test();
    assert_eq!(requests, [Request::NewWindow(None)]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn settings_written_back_keep_what_was_edited_in_the_file_meanwhile() {
    let (mut folio, a, b, dir) = two_windows("windows-config-edits");
    let path = dir.join("config.json");
    for key in [a, b] {
        folio.app(key).store.config_path = Some(path.clone());
    }
    // 程序运行期间，用户在 folio 之外手动修改了配置文件，之后在设置页中修改了另一项。
    std::fs::write(&path, r#"{"editor": {"size": 16}}"#).unwrap();
    folio.app(a).settings_toggle(Setting::WordWrap);
    folio.settle_for_test();

    let (config, _) = Config::load_from(&path);
    assert_eq!(
        (config.editor_size, config.word_wrap),
        (Some(16.0), Some(true))
    );
    // 手动修改的字号没有被覆盖，两个窗口都已应用。
    for key in [a, b] {
        assert_eq!(folio.app(key).config, config);
        assert_eq!(folio.app(key).fonts.code, 16.0);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn standalone_and_workspace_frames_survive_separate_launches() {
    use folio_config::{State, WindowFrame};

    let dir = sample_folder("window-placement");
    let path = dir.join("state.json");
    let workspace = WindowFrame {
        position: Some((-1650.0, 72.0)),
        width: 1024.0,
        height: 708.0,
        scale: 1.25,
        maximized: true,
    };
    let document = WindowFrame {
        position: Some((160.0, 42.0)),
        width: 682.0,
        height: 590.0,
        scale: 1.5,
        maximized: false,
    };

    // 离屏窗口用已测得的正常尺寸，走与退出时相同的现场保存流程。
    let mut first = app_with(&dir.join("short.rs"), false);
    first.window.frame = Some(workspace);
    first.prepare_exit();
    first.state.save_to(&path).unwrap();

    let mut single = blank_app(false);
    single.init_standalone_doc();
    single.state = State::load_from(&path);
    assert_eq!(single.saved_window_frame(), None);
    single.window.frame = Some(document);
    single.prepare_exit();
    single.state.save_to(&path).unwrap();

    let mut next = blank_app(false);
    next.state = State::load_from(&path);
    assert_eq!(next.saved_window_frame(), Some(workspace));
    next.init_standalone_doc();
    assert_eq!(next.saved_window_frame(), Some(document));
    next.config.restore_window = Some(false);
    assert_eq!(next.saved_window_frame(), None);
    next.window.frame = Some(workspace);
    next.prepare_exit();
    assert_eq!(next.state.standalone_window, Some(document));

    first.state = State::load_from(&path);
    first.state.window = Some(document);
    assert_eq!(first.saved_window_frame(), Some(workspace));
    first.config.restore_window = Some(false);
    assert_eq!(first.saved_window_frame(), None);
}

#[test]
fn legacy_window_records_do_not_trigger_folder_restore() {
    let first = search_folder("windows-restore-a");
    let second = search_folder("windows-restore-b");
    let state_path = first.with_file_name("windows-restore-state.json");
    let _ = std::fs::remove_file(&state_path);
    let template = crate::folio::Template {
        config_path: None,
        state_path: Some(state_path.clone()),
        backup_root: None,
    };
    let mut folio = Folio::new(None, Some(template));
    let a = folio.add_detached(app_with(&first, false));
    let b = folio.add_detached(app_with(&second, false));
    folio.set_active(a);
    folio.remember_windows_for_test();
    let root = |folio: &mut Folio, key| folio.app(key).editor.root().map(Path::to_path_buf);
    let others = State::load_from(&state_path).others;
    assert_eq!(
        others,
        [root(&mut folio, b).unwrap()],
        "当前窗口的由它自己记在 `last`"
    );

    // 下次启动只打开空白文稿，保留此前的目录记录供旧版本读取。
    let mut editor = Editor::default();
    let state = State::load_from(&state_path);
    let (problems, _) = crate::open_launch_targets(
        &mut editor,
        &crate::cli::Args::default(),
        &Config::default(),
        &state,
        None,
    );
    assert!(problems.is_empty());
    assert!(editor.root().is_none());
    assert_eq!(editor.documents.len(), 1);
    assert!(editor.active().unwrap().path.is_none());
    assert_eq!(state.others, others);
    let _ = std::fs::remove_dir_all(&first);
    let _ = std::fs::remove_dir_all(&second);
    let _ = std::fs::remove_file(&state_path);
    let _ = std::fs::remove_file(state_path.with_extension("lock"));
}

/// 在一个窗口剪切、到另一个窗口的目录里粘贴。
///
/// 回归：此前的实现在一个窗口剪切、到另一个窗口粘贴时失败，只能移动本窗口目录里的文件；
/// 文件移过去以后，剪切那边打开着的文档要跟到新位置。
#[test]
fn files_cut_in_one_window_move_into_another_windows_folder() {
    let a_dir = search_folder("windows-move-a");
    let b_dir = search_folder("windows-move-b");
    let notes = a_dir.join("notes.txt");
    std::fs::write(&notes, "笔记\n").unwrap();
    let mut folio = Folio::new(None, None);
    let a = folio.add_detached(app_with(&notes, false));
    let b = folio.add_detached(app_with(&b_dir.join("src/main.rs"), false));

    let owner = folio.app(a).workspace_folder_of(&notes).unwrap();
    let held = folio_config::WorkspaceLayout::new(owner)
        .try_acquire_lock()
        .unwrap()
        .unwrap();
    folio.app(a).cut_entries(std::slice::from_ref(&notes));
    folio.app(b).clipboard.copied_files = vec![notes.clone()];
    folio.app(b).paste_into_tree();
    folio.settle_for_test();
    assert!(notes.exists());
    drop(held);

    folio.app(a).cut_entries(std::slice::from_ref(&notes));
    folio.app(b).clipboard.copied_files = vec![notes.clone()];
    let target = folio.app(b).editor.workspace.as_ref().unwrap().target_dir();
    folio.app(b).paste_into_tree();
    folio.settle_for_test();

    let moved = target.join("notes.txt");
    assert!(moved.exists() && !notes.exists());
    let doc = folio.app(a).editor.active().unwrap();
    assert_eq!(doc.path.as_deref(), Some(moved.as_path()));
    assert!(
        folio.app(b).link.shared.cut_files.borrow().is_empty(),
        "只移一次"
    );
    let _ = std::fs::remove_dir_all(&a_dir);
    let _ = std::fs::remove_dir_all(&b_dir);
}

/// 开着热退出时，已写进备份的文档在退出时不再询问。
///
/// 回归：此前的实现只要有未保存的文档就要询问，macOS 上取消退出会让系统注销和关机随之中断。
/// 没写过备份的文档、关了热退出的文档仍然要问。
#[test]
fn unsaved_files_already_backed_up_do_not_need_asking_at_quit() {
    let dir = search_folder("windows-quit-backed-up");
    let root = super::workspace::session::backup_root("windows-quit-backed-up");
    let mut app = app_with(&dir.join("src/main.rs"), false);
    app.backup.root = Some(root.clone());
    assert!(!app.asks_before_quit());

    app.run(Command::Insert("// 还没存\n".into()));
    assert!(app.asks_before_quit(), "还没写过备份");
    super::workspace::session::back_up_now(&mut app);
    assert!(
        !app.asks_before_quit(),
        "已写进备份，退出时再按当前内容写一次"
    );
    // 退出时按当前内容再写一次：备份之后又输入的内容也在里面。
    app.run(Command::Insert("// 又改了\n".into()));
    assert!(!app.asks_before_quit());
    app.prepare_exit();
    let folder = app.editor.workspace.as_ref().unwrap().root.clone();
    let backups = folio_editor::backup::Backups::new(&root, Some(&folder)).read_all();
    let text = backups[0].text().unwrap();
    assert!(text.starts_with("// 还没存\n// 又改了\n"), "{text:?}");

    app.config.hot_exit = Some(false);
    assert!(app.asks_before_quit());
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn dragging_tabs_outside_window_detaches_to_new_window_or_transfers_to_other_window() {
    let (mut folio, a, b, dir) = two_windows("windows-tab-drag-out");
    {
        let src = folio.app(a);
        src.window.test_origin = Some((0.0, 0.0));
        src.new_file();
        src.run(Command::Insert("detached note".into()));
        paint(src);
    }
    let scale = folio.app(a).window_bounds().unwrap().scale;
    {
        let dst = folio.app(b);
        dst.window.test_origin = Some((3000.0 * scale, 0.0));
        paint(dst);
    }
    folio.settle_for_test();

    // 1. 拖出窗口到空白桌面区域 -> 请求拆分为独立新窗口，位置落在释放坐标。
    let doc_id = folio.app(a).editor.active().unwrap().id;
    {
        let src = folio.app(a);
        let tab = src.hits.tabs.last().unwrap().tab;
        let sx = tab.x + tab.w / 2.0;
        let sy = tab.y + tab.h / 2.0;
        src.on_mouse_move(sx, sy);
        src.on_mouse_down(MouseButton::Left);
        src.on_mouse_move(-180.0, -40.0);
        src.on_mouse_up(MouseButton::Left);
    }
    let (requests, _) = folio.settle_for_test();
    assert_eq!(
        requests,
        vec![Request::DetachTabsToWindow {
            from: a,
            docs: vec![doc_id],
            active: doc_id,
            position: Some((
                (-180.0 * scale).round() as i32,
                (-40.0 * scale).round() as i32
            )),
            copy: false,
        }]
    );

    // 2. 拖入另一窗口的外框区域 -> 请求跨窗口合并到目标窗口 b。
    {
        let src = folio.app(a);
        let tab = src.hits.tabs.last().unwrap().tab;
        let sx = tab.x + tab.w / 2.0;
        let sy = tab.y + tab.h / 2.0;
        src.on_mouse_move(sx, sy);
        src.on_mouse_down(MouseButton::Left);
        src.on_mouse_move(3050.0, 40.0);
        src.on_mouse_up(MouseButton::Left);
    }
    let (requests, _) = folio.settle_for_test();
    assert_eq!(
        requests,
        vec![Request::TransferTabsToWindow {
            from: a,
            to: b,
            docs: vec![doc_id],
            active: doc_id,
            copy: false,
        }]
    );

    // 3. 实际执行跨窗口转移并保留未保存文本和撤销历史；按住 Option 复制则保留原标签。
    folio.transfer_tabs_between_windows(a, b, &[doc_id], doc_id, true);
    assert!(folio.app(a).editor.index_of(doc_id).is_some());
    assert_eq!(
        folio
            .app(b)
            .editor
            .active()
            .unwrap()
            .text()
            .rope()
            .unwrap()
            .to_string(),
        "detached note"
    );

    folio.transfer_tabs_between_windows(a, b, &[doc_id], doc_id, false);
    assert!(folio.app(a).editor.index_of(doc_id).is_none());
    let dst = folio.app(b);
    assert_eq!(dst.editor.tabs().len(), 2);
    dst.run(Command::Undo);
    assert_eq!(dst.editor.active().unwrap().text().end_pos(), 0);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn files_opened_from_outside_never_mount_remembered_folders() {
    let ws = folio_config::files::canonicalize(sample_folder("external-open-ws")).unwrap();
    let vault = folio_config::files::canonicalize(sample_folder("external-open-vault")).unwrap();
    let loose = folio_config::files::canonicalize(sample_folder("external-open-loose")).unwrap();
    let current = ws.join("current.md");
    let outside = loose.join("outside.md");
    let note = vault.join("note.md");
    for (path, text) in [
        (&current, "# Current\n"),
        (&outside, "# Outside\n"),
        (&note, "# Vault\n"),
    ] {
        std::fs::write(path, text).unwrap();
    }
    let target = |path: &Path| crate::cli::Target {
        path: path.to_path_buf(),
        line: None,
        col: None,
    };

    let mut folio = Folio::new(None, None);
    let mut app = blank_app(false);
    app.panels.sidebar.legacy_chrome = false;
    app.config.auto_save = Some(folio_config::AutoSave::Off);
    app.open_folder_now(&ws);
    app.open_path(&current);
    app.state.register_notebook(&vault);
    let key = folio.add_detached(app);
    folio.set_active(key);
    folio.settle_for_test();

    // 外部打开命令在新标签中打开文件，保留当前文稿。
    use crate::folio::ExternalOpenPlan;
    assert_eq!(
        folio.external_open_plan_for_test(&[target(&outside)]),
        ExternalOpenPlan::ExistingWindow(key)
    );
    folio.app(key).open_files(&[target(&outside)]);
    let paths: Vec<_> = (folio.app(key).editor.tabs().iter())
        .filter_map(|d| d.path.clone())
        .collect();
    assert!(
        paths.contains(&current) && paths.contains(&outside),
        "{paths:?}"
    );
    assert_eq!(folio.app(key).editor.root(), Some(ws.as_path()));

    // 即使历史记录中有另一个目录，也仅打开文件。
    assert_eq!(
        folio.external_open_plan_for_test(&[target(&note)]),
        ExternalOpenPlan::ExistingWindow(key)
    );
    folio.app(key).open_files(&[target(&note)]);
    assert_eq!(folio.app(key).editor.root(), Some(ws.as_path()));
    assert!(folio.app(key).has_open_document(&note));

    for path in [ws, vault, loose] {
        let _ = std::fs::remove_dir_all(path);
    }
}

#[test]
fn a_dropped_file_preserves_dirty_documents_without_a_workspace_switch() {
    let ws = folio_config::files::canonicalize(sample_folder("deferred-open-ws")).unwrap();
    let vault = folio_config::files::canonicalize(sample_folder("deferred-open-vault")).unwrap();
    let draft = ws.join("draft.md");
    let note = vault.join("note.md");
    std::fs::write(&draft, "# Draft\n").unwrap();
    std::fs::write(&note, "# Vault\n").unwrap();

    let mut folio = Folio::new(None, None);
    let mut app = blank_app(false);
    app.panels.sidebar.legacy_chrome = false;
    app.config.auto_save = Some(folio_config::AutoSave::Off);
    app.open_folder_now(&ws);
    app.open_path(&draft);
    app.editor.load_active();
    app.poll_loads();
    app.run(Command::Insert("未保存 ".into()));
    app.state.register_notebook(&vault);
    let key = folio.add_detached(app);
    folio.set_active(key);
    folio.settle_for_test();

    folio.app(key).drop_plain(&note, None);
    let app = folio.app(key);
    assert!(app.closing.prompt.is_none());
    assert_eq!(app.editor.root(), Some(ws.as_path()));
    assert_eq!(
        app.editor.active().and_then(|d| d.path.as_ref()),
        Some(&note)
    );
    let previous = app
        .editor
        .documents
        .iter()
        .find(|doc| doc.path.as_ref() == Some(&draft))
        .unwrap();
    assert!(previous.is_dirty());
    assert_eq!(
        previous.text_range(0, usize::MAX).as_deref(),
        Some("未保存 # Draft\n")
    );
    assert_eq!(std::fs::read(&draft).unwrap(), b"# Draft\n");

    for path in [ws, vault] {
        let _ = std::fs::remove_dir_all(path);
    }
}

#[test]
fn nested_folders_are_not_opened_in_two_windows_at_once() {
    let (mut folio, a, b, dir) = two_windows("windows-nested");
    folio
        .app(b)
        .open_folder_now(&sample_folder("windows-nested-b"));
    let original = folio.app(b).editor.root().unwrap().to_owned();
    folio.settle_for_test();
    let src = folio_config::files::canonicalize(dir.join("src")).unwrap();
    let parent = folio_config::files::canonicalize(&dir).unwrap();
    let child = src.join("nested");
    std::fs::create_dir_all(&child).unwrap();

    // 上级目录、下级目录都不在第二个窗口里另开：切到开着 `src` 的窗口并在那里说明。
    for folder in [&parent, &child] {
        folio.app(b).switch_folder(folder);
        let (requests, _) = folio.settle_for_test();
        assert_eq!(requests, [Request::Overlapping(a, folder.to_path_buf())]);
        assert_eq!(folio.app(b).editor.root(), Some(original.as_path()));
    }

    // 应用层处理该请求：切到那个窗口，并在其中提示。
    folio.app(a).warn_overlapping_folder(&parent);
    assert!(
        folio
            .app(a)
            .notice
            .text
            .as_deref()
            .is_some_and(|text| !text.is_empty())
    );

    // 同级的其他目录不受影响。
    let sibling = search_folder("windows-nested-sibling");
    let sibling = folio_config::files::canonicalize(&sibling).unwrap();
    assert!(!folio.app(b).focus_window_with(&sibling));
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&sibling);
}

#[test]
fn quitting_only_standalone_documents_preserves_the_workspace_session() {
    let dir = sample_folder("standalone-restore");
    let root = folio_config::files::canonicalize(&dir).unwrap();
    let other = root.join("src");
    let path = root.join("state.json");
    let mut state = State::default();
    state.set_session(folio_config::Session {
        folder: root.clone(),
        ..Default::default()
    });
    state.last = Some(root.clone());
    state.others = vec![other.clone()];
    state.save_to(&path).unwrap();
    let mut windows = Folio::new(
        None,
        Some(crate::folio::Template {
            config_path: None,
            state_path: Some(path.clone()),
            backup_root: None,
        }),
    );
    let mut app = blank_app(false);
    app.state = State::load_from(&path);
    app.store.state_path = Some(path.clone());
    app.init_standalone_doc();
    let key = windows.add_detached(app);
    windows.app(key).prepare_exit();
    windows.remember_windows_for_test();
    let stored = State::load_from(&path);
    assert_eq!(stored.last, Some(root));
    assert_eq!(stored.others, [other]);
}

#[test]
fn a_hidden_document_must_not_replace_the_reopened_workspace_frame() {
    use folio_config::{Session, WindowFrame};
    let dir = sample_folder("reused-workspace");
    let root = folio_config::files::canonicalize(&dir).unwrap();
    let workspace = WindowFrame {
        position: Some((210.0, 120.0)),
        width: 1000.0,
        height: 720.0,
        scale: 2.0,
        maximized: false,
    };
    let document = WindowFrame {
        position: Some((900.0, 256.0)),
        width: 660.0,
        ..workspace
    };
    let mut app = blank_app(false);
    app.state.set_session(Session {
        folder: root.clone(),
        window: Some(workspace),
        ..Default::default()
    });
    app.init_standalone_doc();
    app.window.frame = Some(document);
    app.hide_window();
    app.open_folder_now(&root);
    app.raise();
    assert!(!app.window.standalone_doc);
    app.prepare_exit();
    assert_eq!(
        app.state.session_for(&root).unwrap().window,
        Some(workspace)
    );
}

#[test]
fn an_external_open_reuses_a_tab_restored_from_a_draft() {
    use crate::folio::ExternalOpenPlan;
    let dir = sample_folder("recovered-tab-routing");
    let path = folio_config::files::canonicalize(dir.join("short.rs")).unwrap();
    let mut app = blank_app(false);
    app.panels.sidebar.legacy_chrome = false;
    app.config.auto_save = Some(folio_config::AutoSave::Off);
    app.editor.open(&path);
    app.run(Command::Insert("unsaved text".into()));
    let id = app.editor.active().unwrap().id;
    app.editor.new_untitled();
    app.state.register_notebook(path.parent().unwrap());
    let mut windows = Folio::new(None, None);
    let key = windows.add_detached(app);
    let targets = [crate::cli::Target {
        path,
        line: None,
        col: None,
    }];
    assert_eq!(
        windows.external_open_plan_for_test(&targets),
        ExternalOpenPlan::ExistingWindow(key)
    );
    let app = windows.app(key);
    app.open_files(&targets);
    assert_eq!(app.editor.active().unwrap().id, id);
    assert!(app.editor.active().unwrap().is_dirty());
    assert_eq!(app.editor.documents.len(), 2);
    assert!(app.editor.root().is_none());
}

#[test]
fn opening_a_known_folder_uses_its_own_position_before_cascading() {
    use folio_config::{Session, WindowFrame};
    let dir = sample_folder("workspace-cascade");
    let root = folio_config::files::canonicalize(&dir).unwrap();
    let mut app = blank_app(false);
    let saved = WindowFrame {
        position: Some((140.0, 200.0)),
        width: 1000.0,
        height: 740.0,
        scale: 2.0,
        maximized: true,
    };
    app.state.set_session(Session {
        folder: root.clone(),
        window: Some(saved),
        ..Default::default()
    });
    app.open_folder_now(&root);
    let offset = (330.0, 420.0);
    app.opening.cascade = Some((offset, 1.0));
    assert_eq!(app.opening_window_frame(1280., 820.), Some(saved));
    app.config.restore_window = Some(false);
    app.opening.cascade = Some((offset, 1.0));
    let frame = app.opening_window_frame(1280., 820.).unwrap();
    assert_eq!(frame.position, Some(offset));
    assert!(!frame.maximized);
}

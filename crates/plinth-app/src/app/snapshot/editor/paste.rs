//! 粘贴的测试：Markdown 中的链接与图片、其他文档中的路径、文件树中的复制粘贴（文件，以及
//! 粘贴为新文件的文本与图片）。

use super::*;
use crate::keymap::KeyCode::Char;
use navigation::press;

/// 在 `dir` 的 `docs` 子目录中写入内容为 `text` 的 `notes.md` 并打开，光标放在末尾。
fn open_markdown(app: &mut App, dir: &Path, text: &str) -> PathBuf {
    let path = dir.join("docs/notes.md");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, text).unwrap();
    app.open_path(&path);
    let end = text.chars().count();
    app.select(end, end);
    path
}

fn text(app: &App) -> String {
    let doc = app.editor.active().unwrap();
    doc.text_range(0, doc.text().end_pos()).unwrap()
}

fn selected(app: &App) -> String {
    let doc = app.editor.active().unwrap();
    let range = doc.selection.range();
    doc.text_range(range.start, range.end).unwrap()
}

#[test]
fn files_pasted_into_markdown_become_links_and_outside_images_are_copied() {
    let dir = search_folder("paste-files");
    let mut app = app_with(&dir, false);
    open_markdown(&mut app, &dir, "看这里：");

    // 项目之外的图片复制到文档旁边再引用；项目里的文件按相对路径引用，多项之间用空格隔开。
    let outside = std::env::temp_dir().join(format!("plinth-paste-{}.png", std::process::id()));
    std::fs::write(&outside, b"png").unwrap();
    app.clipboard.copied_files = vec![dir.join("a.txt"), outside.clone()];
    app.paste();
    let photo = outside.file_name().unwrap().to_string_lossy().into_owned();
    let stem = photo.trim_end_matches(".png");
    assert_eq!(
        text(&app),
        format!("看这里：[a.txt](../a.txt) ![{stem}]({photo})")
    );
    assert_eq!(
        std::fs::read(dir.join("docs").join(&photo)).unwrap(),
        b"png"
    );

    // 只粘贴一项时选中链接文字，直接键入即可替换。
    app.clipboard.copied_files = vec![dir.join("src/main.rs")];
    app.paste();
    assert_eq!(selected(&app), "main.rs");
    assert!(text(&app).ends_with("[main.rs](../src/main.rs)"));

    let _ = std::fs::remove_file(&outside);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_image_pasted_into_markdown_is_saved_beside_the_document() {
    let dir = search_folder("paste-image");
    let mut app = app_with(&dir, false);
    open_markdown(&mut app, &dir, "");

    app.clipboard.copied_image = Some(b"first".to_vec());
    app.paste();
    assert_eq!(text(&app), "![image](image.png)");
    assert_eq!(selected(&app), "image");
    assert_eq!(std::fs::read(dir.join("docs/image.png")).unwrap(), b"first");

    // 再粘贴一张：不覆盖已有的图片。
    app.select(19, 19);
    app.paste();
    assert!(text(&app).ends_with("![image-1](image-1.png)"));
    assert_eq!(
        std::fs::read(dir.join("docs/image-1.png")).unwrap(),
        b"first"
    );

    // 剪贴板中同时有文本和图片时（例如从表格中复制）粘贴文本。
    let end = text(&app).chars().count();
    app.select(end, end);
    app.clipboard.copied = Some("单元格".into());
    app.paste();
    assert!(text(&app).ends_with("单元格"));
    assert!(!dir.join("docs/image-2.png").exists());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn draft_images_are_recoverable_until_the_first_successful_save() {
    let dir = sample_folder("draft-images");
    let mut app = blank_app(false);
    app.new_file();
    let id = app.editor.active().unwrap().id;
    app.clipboard.copied_image = Some(b"first".to_vec());
    app.paste();
    let draft = text(&app);
    assert_eq!(selected(&app), "image");
    let url = draft
        .strip_prefix("![image](")
        .unwrap()
        .strip_suffix(')')
        .unwrap();
    let source = plinth_preview::links::local_target(None, url).unwrap();
    assert_eq!(source.parent(), App::draft_images_dir().as_deref());
    assert_eq!(std::fs::read(&source).unwrap(), b"first");
    app.on_picked(Pick::SaveAs(id), None);
    assert_eq!(text(&app), draft);

    // 丢失、被替换的临时文件不能导致写出坏链或复制无关内容。
    let target = dir.join("随笔.md");
    std::fs::write(&source, b"other").unwrap();
    assert!(!app.save_document(id, Some(target.clone())));
    assert_eq!(text(&app), draft);
    assert!(!target.exists() && !dir.join("image.png").exists());
    std::fs::write(&source, b"first").unwrap();

    // 图片写出成功但正文发布失败，不能改变未命名标签和撤销历史。
    let blocked = dir.join("blocked.md");
    std::fs::create_dir(&blocked).unwrap();
    assert!(!app.save_document(id, Some(blocked)));
    assert!(app.editor.active().unwrap().path.is_none());
    assert_eq!(text(&app), draft);
    app.run(Command::Undo);
    assert_eq!(text(&app), "");
    app.run(Command::Redo);
    assert_eq!(text(&app), draft);

    // 选择位置后，另一进程在复制图片期间抢先创建了文稿。不能覆盖它。
    let late = dir.join("late.md");
    let result = app
        .editor
        .active_mut()
        .unwrap()
        .save_draft_as(late.clone(), || {
            std::fs::write(&late, "其他进程")?;
            Ok(vec![plinth_core::Change {
                start: 9,
                removed: url.to_owned(),
                inserted: "image.png".into(),
            }])
        });
    assert!(result.is_err());
    assert_eq!(std::fs::read_to_string(late).unwrap(), "其他进程");
    assert!(app.editor.active().unwrap().path.is_none());
    assert_eq!(text(&app), draft);

    // 重启后只靠恢复的正文就能找回临时图片。同图只复制一次，保留用户编辑的替代文字。
    let mut recovered = blank_app(false);
    recovered.new_file();
    let id = recovered.editor.active().unwrap().id;
    let original = format!("图示：![示例]({url})\n\n{draft}\n\n`{draft}`");
    recovered.run(Command::Insert(original.clone()));
    recovered.config.markdown_image_folder = Some("${filename}.assets".into());
    recovered.config.markdown_image_name = Some("${filename}-shot".into());
    let assets = dir.join("随笔.assets");
    std::fs::create_dir(&assets).unwrap();
    std::fs::write(assets.join("随笔-shot.png"), b"existing").unwrap();
    assert!(recovered.save_document(id, Some(target.clone())));
    let link = "随笔.assets/随笔-shot-1.png";
    let saved = format!("图示：![示例]({link})\n\n![image]({link})\n\n`{draft}`");
    assert_eq!(std::fs::read_to_string(&target).unwrap(), saved);
    assert_eq!(
        std::fs::read(assets.join("随笔-shot.png")).unwrap(),
        b"existing"
    );
    assert_eq!(std::fs::read(dir.join(link)).unwrap(), b"first");
    assert_eq!(std::fs::read_dir(assets).unwrap().count(), 2);
    assert_eq!(text(&recovered), saved);
    assert!(!recovered.editor.active().unwrap().is_dirty());
    recovered.run(Command::Undo);
    assert_eq!(text(&recovered), original);
    assert_eq!(std::fs::read(source).unwrap(), b"first");
    recovered.run(Command::Redo);
    assert_eq!(text(&recovered), saved);
    assert!(!recovered.editor.active().unwrap().is_dirty());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn draft_images_respect_workspace_locks_and_reject_escaping_settings() {
    let dir = sample_folder("draft-images-locked");
    let mut app = app_with(&dir, false);
    app.editor.new_untitled_note();
    let id = app.editor.active().unwrap().id;
    app.paste_image(b"draft");
    let original = text(&app);
    let path = dir.join("note.md");
    let lock = plinth_config::WorkspaceLayout::new(app.editor.root().unwrap())
        .try_acquire_lock()
        .unwrap()
        .unwrap();
    app.panels.project_image_folder = Some("images".into());
    assert!(!app.save_document(id, Some(path.clone())));
    assert!(!dir.join("images").exists());
    drop(lock);
    app.panels.project_image_folder = Some("../outside".into());
    assert!(!app.save_document(id, Some(path.clone())));
    assert!(!path.exists());
    assert_eq!(text(&app), original);
    app.panels.project_image_folder = Some("images".into());
    assert!(app.save_document(id, Some(path)));
    assert_eq!(text(&app), "![image](images/image.png)");
    assert_eq!(
        std::fs::read(dir.join("images/image.png")).unwrap(),
        b"draft"
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_tree_copies_files_and_pastes_text_and_images_as_new_files() {
    let folder = search_folder("paste-tree");
    let mut app = app_with(&folder, false);
    // 文件树中的路径以工作区的根目录为准（可能是解析过符号链接的真实路径）。
    let dir = app.editor.root().unwrap().to_path_buf();
    let select = |app: &mut App, path: &Path| {
        let ws = app.editor.workspace.as_mut().unwrap();
        ws.reveal(path);
        app.focus = Focus::Tree;
    };
    let selected_path = |app: &App| {
        let ws = app.editor.workspace.as_ref().unwrap();
        ws.selected_entry().map(|e| e.path.clone())
    };

    // ⌘C 复制选中的文件本身，⌘V 粘贴到同一目录中，得到副本并选中该副本。
    select(&mut app, &dir.join("a.txt"));
    assert!(press(&mut app, &["cmd"], Char('c')));
    assert_eq!(app.clipboard.copied_files, [dir.join("a.txt")]);
    assert!(press(&mut app, &["cmd"], Char('v')));
    let copy = dir.join("a 副本.txt");
    assert_eq!(
        std::fs::read(&copy).unwrap(),
        std::fs::read(dir.join("a.txt")).unwrap()
    );
    assert_eq!(selected_path(&app), Some(copy));

    // 选中目录时粘贴到该目录中，目录连同内容一起复制；粘贴的正是选中的目录时，
    // 在旁边复制出副本。
    std::fs::create_dir(dir.join("src/inner")).unwrap();
    select(&mut app, &dir.join("src"));
    app.clipboard.copied_files = vec![dir.join("Cargo.toml"), dir.join("src")];
    app.paste();
    assert!(dir.join("src/Cargo.toml").is_file());
    assert!(dir.join("src 副本/main.rs").is_file());
    assert_eq!(selected_path(&app), Some(dir.join("src 副本")));
    // 目录不能粘贴到该目录内部更深的位置：选中 `src/inner` 后再粘贴 `src`。
    select(&mut app, &dir.join("src/inner"));
    app.clipboard.copied_files = vec![dir.join("src")];
    app.paste();
    assert!(
        app.notice
            .text
            .as_deref()
            .is_some_and(|m| m.contains("自身内部"))
    );

    // 剪贴板中只有文本：粘贴为新文件。名字输入行里填好按内容猜的名字，选中主名，直接键入即
    // 替换；按 ↩ 新建并打开，内容就是剪贴板中的文本。
    select(&mut app, &dir.join("Cargo.toml"));
    app.clipboard.copied_files.clear();
    app.clipboard.copied = Some("{\"name\": \"plinth\"}".into());
    app.paste();
    let entry = app.panels.name_input.as_ref().expect("打开名字输入行");
    assert_eq!(entry.dir, dir);
    assert_eq!(entry.field.text(), "untitled.json");
    assert_eq!(entry.field.selected_text(), "untitled");
    assert_eq!(app.focus, Focus::Prompt);
    app.edit_field(|f| f.insert("package"));
    app.submit_prompt();
    assert!(app.panels.name_input.is_none());
    assert_eq!(
        std::fs::read_to_string(dir.join("package.json")).unwrap(),
        "{\"name\": \"plinth\"}"
    );
    let doc = app.editor.active().unwrap();
    assert_eq!(
        doc.path.as_deref(),
        Some(dir.join("package.json").as_path())
    );

    // 剪贴板中只有图片：同样粘贴为新文件，建议的名字是 `image.png`。按 Esc 不新建。
    app.clipboard.copied = None;
    app.clipboard.copied_image = Some(b"png".to_vec());
    select(&mut app, &dir.join("Cargo.toml"));
    app.paste();
    assert_eq!(
        app.panels.name_input.as_ref().unwrap().field.text(),
        "image.png"
    );
    app.close_name_input();
    assert!(!dir.join("image.png").exists());
    select(&mut app, &dir.join("Cargo.toml"));
    app.paste();
    app.submit_prompt();
    assert_eq!(std::fs::read(dir.join("image.png")).unwrap(), b"png");
    select(&mut app, &dir.join("Cargo.toml"));
    app.paste();
    assert_eq!(
        app.panels.name_input.as_ref().unwrap().field.text(),
        "image-1.png"
    );
    app.close_name_input();

    // 右键菜单：剪贴板中有文件、文本或图片时可以粘贴，剪贴板为空时「粘贴」灰显。
    assert!(app.can_paste_into_tree());
    app.clipboard.copied_image = None;
    app.clipboard.copied = Some("文本".into());
    assert!(app.can_paste_into_tree());
    app.clipboard.copied = None;
    assert!(!app.can_paste_into_tree());

    let _ = std::fs::remove_dir_all(&folder);
}

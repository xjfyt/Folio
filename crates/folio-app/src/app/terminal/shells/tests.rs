//! `shells` 的测试：Unix 和 Windows 上列出哪些 shell、顺序，WSL 列表的解析，程序名的取法。

use super::*;

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn packaged_terminal_ignores_stale_helper() {
    let dir = tempfile::tempdir().unwrap();
    let program = |name: &str| {
        dir.path()
            .join(format!("{name}{}", std::env::consts::EXE_SUFFIX))
    };
    let packaged = program("Folio");
    let old = program("plinth");
    let dev = program("folio");
    let helper = program("Folio-pty");
    let legacy = program("plinth-pty");
    std::fs::write(&legacy, []).unwrap();
    assert_eq!(helper_beside(&old), Some(legacy));
    assert_eq!(helper_beside(&dev), None);
    assert_eq!(helper_beside(&packaged), None);
    let built = program("folio-pty");
    std::fs::write(&built, []).unwrap();
    assert_eq!(helper_beside(&dev), Some(built));
    std::fs::write(&helper, []).unwrap();
    assert_eq!(helper_beside(&old), Some(helper.clone()));
    assert_eq!(helper_beside(&packaged), Some(helper));
}

fn names(shells: &[ShellChoice]) -> Vec<&str> {
    shells.iter().map(|shell| shell.name.as_str()).collect()
}

#[test]
fn unix_lists_what_exists_with_the_default_first() {
    let list = "# 注释\n/bin/bash\n/bin/csh\n/bin/sh\n/bin/zsh\n/usr/bin/bash\n";
    let exists = |path: &str| ["/bin/bash", "/bin/zsh", "/usr/bin/bash"].contains(&path);

    let shells = unix_shells(list, Some("/bin/bash"), exists);
    assert_eq!(names(&shells), ["bash", "zsh"]);
    assert_eq!(shells[0].command, "/bin/bash");

    // 没有默认 shell 时按固定顺序；同名只留第一个。
    let shells = unix_shells(list, None, exists);
    assert_eq!(names(&shells), ["zsh", "bash"]);
    assert_eq!(shells[1].command, "/bin/bash");
}

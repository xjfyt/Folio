//! 影响范围计算的测试：改动的文件如何带出依赖这些包的包，以及全局文件的影响。

use super::*;

mod inputs;
mod metadata;

fn member(name: &str, dir: &str, deps: &[&str]) -> Member {
    Member {
        name: name.to_owned(),
        dir: PathBuf::from(dir),
        deps: deps.iter().map(|d| (*d).to_owned()).collect(),
    }
}

#[test]
fn changes_pull_in_the_crates_that_depend_on_them() {
    // 依赖链为 `folio-core` ← `folio-editor` ← {`folio-app`, `xtask`}；`folio-render` 不依赖任何包。
    let members = [
        member(
            "folio-app",
            "crates/folio-app",
            &["folio-editor", "folio-core"],
        ),
        member("folio-core", "crates/folio-core", &[]),
        member("folio-editor", "crates/folio-editor", &["folio-core"]),
        member("folio-render", "crates/folio-render", &[]),
        member("xtask", "xtask", &["folio-editor"]),
    ];
    let affected = |files: &[&str]| {
        let files: Vec<PathBuf> = files.iter().map(PathBuf::from).collect();
        affected(&members, &files)
    };
    assert_eq!(
        affected(&["crates/folio-render/src/lib.rs"]),
        ["folio-render"]
    );
    assert_eq!(affected(&["crates/folio-app/src/app.rs"]), ["folio-app"]);
    assert_eq!(
        affected(&["crates/folio-core/src/text.rs"]),
        ["folio-app", "folio-core", "folio-editor", "xtask"]
    );
    assert!(affected(&["docs/zh-CN/README.md"]).is_empty());
    let real = super::members(&root()).unwrap();
    for (file, consumer) in [
        ("docs/changelog/zh-CN.md", "folio-app"),
        ("crates/folio-app/testdata/theme-reading.md", "folio-app"),
        (
            "crates/folio-web/assets/zh-CN/声学与波谱/STFT 与语谱图窗函数.md",
            "folio-web",
        ),
        (
            "crates/folio-theme/testdata/plinth.ash/theme.toml",
            "folio-app",
        ),
        ("docs/schemas/theme-v1.schema.json", "folio-theme"),
        ("docs/schemas/config-v1.schema.json", "folio-config"),
        ("docs/schemas/plugin.schema.json", "folio-config"),
        (
            "crates/folio-plugin/testdata/transform/plugin.json",
            "folio-plugin",
        ),
        (
            "crates/folio-plugin/testdata/transform/plugin.json",
            "folio-app",
        ),
    ] {
        assert!(
            super::affected(&real, &[PathBuf::from(file)])
                .iter()
                .any(|p| p == consumer),
            "{file}"
        );
    }
    // 根目录的 `Cargo.lock`、`VERSION` 变了时全部 5 个包都要测。
    assert_eq!(affected(&["Cargo.lock"]).len(), 5);
    assert_eq!(affected(&["VERSION"]).len(), 5);
}

#[test]
fn workspace_dependencies_follow_the_layers() {
    let members = members(&root()).unwrap();
    assert_eq!(layer_violations(&members), Vec::<String>::new());
    // 控件可使用底层语义色，但不得引用应用，主题解析也不能反过来依赖控件。
    let upward = [
        member(
            "folio-cpui",
            "crates/folio-cpui",
            &["folio-theme", "folio-app"],
        ),
        member("folio-theme", "crates/folio-theme", &["folio-cpui"]),
    ];
    assert_eq!(
        layer_violations(&upward),
        ["folio-cpui → folio-app", "folio-theme → folio-cpui"]
    );
    // 未登记的依赖会被报告。
    let extra = ["folio-core", "folio-theme", "folio"]
        .map(|name| member(name, &format!("crates/{name}"), &["folio-render"]));
    assert_eq!(
        layer_violations(&extra),
        [
            "folio-core → folio-render",
            "folio-theme → folio-render",
            "folio → folio-render"
        ]
    );
}

#[test]
fn crate_clippy_configs_repeat_the_root_settings() {
    let root = root();
    let (violations, copies) = clippy_violations(&root, &members(&root).unwrap()).unwrap();
    assert_eq!(violations, Vec::<String>::new());
    // 至少有一个 crate 有自己的配置，否则上面什么都没有检查。
    assert!(copies > 0);

    // 缺少的设置行被报告；注释和空行不参与比较。
    let base = clippy_settings("# 说明\na = 1\n\nb = [\n    \"x\",\n]\n");
    assert_eq!(base, ["a = 1", "b = [", "\"x\",", "]"]);
    let copy = clippy_settings("b = [\n    \"x\",\n    \"y\",\n]\n");
    assert_eq!(missing_settings(&base, &copy), ["a = 1"]);
}

mod source_rules;

/// Windows 的验证、持锁和启动顺序。Rust 调用点由 `source_rules` 检查。
#[test]
fn updater_security_invariants_hold() {
    let updates = root().join("crates/folio-app/src/updates");
    let ps1 = std::fs::read_to_string(updates.join("installer/update.ps1")).unwrap();
    let ps1 = ps1
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n");
    let env_pos = ps1
        .find("$env:PLINTH_UPDATE_SHA256")
        .expect("update.ps1 must read PLINTH_UPDATE_SHA256");
    let lock_pos = ps1.find("[System.IO.FileShare]::Read").expect(
        "update.ps1 must hold a read-only FileShare::Read handle across verification and launch",
    );
    let hash_pos = ps1
        .find("ComputeHash($setupLock)")
        .expect("update.ps1 must verify installer hash over the locked FileStream");
    let compare_pos = ps1
        .find("$actualHash -ne $ExpectedSha256")
        .expect("update.ps1 must compare the actual and expected digests");
    let launch_pos = ps1
        .find("Start-Process")
        .expect("update.ps1 must launch installer with Start-Process");
    assert!(
        env_pos < lock_pos
            && lock_pos < hash_pos
            && hash_pos < compare_pos
            && compare_pos < launch_pos,
        "update.ps1 must capture PLINTH_UPDATE_SHA256, lock $Setup read-only, and verify SHA-256 before Start-Process"
    );
}

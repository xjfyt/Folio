//! 与 xtask/scripts/affected-crates.py 共同用真实清单核对工作区边界和依赖方向。

use super::*;
use std::collections::BTreeMap;
use std::fs;

fn workspace() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    let files: BTreeMap<String, Vec<String>> =
        serde_json::from_str(include_str!("../../../tests/dependency-workspace.json")).unwrap();
    for (path, lines) in files {
        let file = root.path().join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, lines.join("\n")).unwrap();
    }
    root
}

#[test]
fn equivalent_declarations_enforce_the_same_layers_and_select_downstream_tests() {
    let root = workspace();
    let theme = root.path().join("crates/theme/Cargo.toml");
    for declaration in [
        "[dependencies.folio-markdown]\nworkspace = true",
        "[dependencies]\nfolio-markdown.workspace = true",
        "[dependencies]\nmd = { package = 'folio-markdown', path = '../md' }",
        "[dependencies]\nfolio-markdown.workspace = true\n[dev-dependencies]\nfolio-markdown.workspace = true",
    ] {
        fs::write(
            &theme,
            format!("[package]\nname = \"folio-theme\"\n{declaration}"),
        )
        .unwrap();
        let graph = members(root.path()).unwrap();
        assert_eq!(
            layer_violations(&graph),
            [
                "folio-theme → folio-markdown",
                "widget → folio-theme",
                "xtask → widget"
            ],
            "{declaration}"
        );
        assert_eq!(
            affected(&graph, &["crates/md/src/lib.rs".into()]),
            ["folio-markdown", "folio-theme", "widget", "xtask"],
            "{declaration}"
        );
    }
}

#[test]
fn only_workspace_dependencies_count_even_with_matching_external_names() {
    let root = workspace();
    let graph = members(root.path()).unwrap();
    assert_eq!(graph.len(), 5);
    let deps = |name: &str| &graph.iter().find(|m| m.name == name).unwrap().deps;
    assert!(deps("folio-core").is_empty());
    // 开发依赖可指向包自身，不涉及跨包分层。
    assert!(deps("folio-markdown").is_empty());
    assert_eq!(
        deps("xtask"),
        &BTreeSet::from(["folio-theme".into(), "widget".into()])
    );
    assert_eq!(
        affected(&graph, &["tools/widget/widget.rs".into()]),
        ["widget", "xtask"]
    );
}

#[test]
fn invalid_manifest_cannot_silently_pass_layer_checks() {
    let root = workspace();
    fs::write(root.path().join("Cargo.toml"), "[workspace").unwrap();
    assert!(members(root.path()).is_err());
}

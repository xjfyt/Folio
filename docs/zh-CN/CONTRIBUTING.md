# 参与 Folio 开发

[English](../../.github/CONTRIBUTING.md) · 简体中文 · [中文文档](README.md) · [行为准则](../../.github/CODE_OF_CONDUCT.md)

Folio 在 [xjfyt/Folio](https://github.com/xjfyt/Folio) 独立开发和维护。功能规划、代码评审和版本发布由本项目维护者负责。一个最小复现、一处翻译改进、一套主题，都可以成为对 Folio 的贡献。

## 报告问题

先搜索[已有 Issue](https://github.com/xjfyt/Folio/issues)。如果同一问题已有人反馈，可以补充能揭示新条件的样本。新问题可以选择[缺陷](https://github.com/xjfyt/Folio/issues/new?template=bug_report.yml)、[文档](https://github.com/xjfyt/Folio/issues/new?template=documentation.yml)或[功能建议](https://github.com/xjfyt/Folio/issues/new?template=feature_request.yml)模板。安全问题按[安全说明](../../.github/SECURITY.md)私下联系维护者。

请带上 Folio 版本、操作系统和使用的视图。涉及输入时，补充输入法、换行格式和选区方向。尽量用临时目录和虚构内容复现，避免上传个人笔记。

> **示例　段首第二次回车多插入了空行**
>
> 初始文档为 `甲 |乙`，其中 `|` 表示光标，`¶` 表示换行。按两次 Enter，预期得到 `甲 ¶¶¶|乙`。再按一次 Backspace，应回到 `甲 ¶¶|乙`。撤销后，刚删掉的换行应恢复。

这组操作已经写进[富文本命令测试](../../crates/folio-richtext/src/commands/tests.rs)。用这样的方式报告问题，维护者可以直接对照文本和光标位置写断言。

## 创建分支

新功能和较大的交互改动，请先开 Issue 讨论，等方向和范围明确后再动手。说清楚你想完成什么、现有流程在哪一步遇到了问题。涉及文件格式、渲染机制或落盘结构时，附上一个小样本和期望结果。小修复和文档改动可以直接发 PR。

1. 从 Folio 默认分支 `main` 的最新提交开始。无写权限时，把开发分支推到自己的 fork。
2. 运行 `git switch -c fix/paragraph-breaks` 创建任务分支。主题用小写英文和连字符，按用途选择 `feat/`、`fix/`、`perf/`、`refactor/`、`docs/` 或 `chore/` 等前缀。
3. 分支和独立工作树都使用上述命名方式，不使用 `codex/` 前缀。将 PR 提交到 `main`。根目录 [AGENTS.md](../../AGENTS.md) 列出英文协作规则。

## 目录分工

| 内容 | 位置 |
| --- | --- |
| 产品代码与测试素材 | 样本放在所属 crate 的 `testdata/` 下。其他 crate 也会读取的样本按下文登记。 |
| 主题、插件和品牌 | 参见 Folio 的 [Schema](../schemas) 和[品牌素材](../../.github/assets/brand)。兼容性验证使用本仓库的测试样本。 |
| 开发工具 | 日常使用 `cargo xtask`。CI 在编译 Rust 前也可以直接调用[辅助脚本](../../xtask/scripts)。 |
| 打包与分发 | 参见[发布手册](../../release/README.md)、[发布测试](../../release/tests)和 [Scoop 清单](../../bucket/folio.json)。 |

### 源码索引

| 模块 | Crates |
| --- | --- |
| 文本、选区与撤销 | [core](../../crates/folio-core) · [editor](../../crates/folio-editor) |
| 解析、源码映射与输入 | [markdown](../../crates/folio-markdown) · [richtext](../../crates/folio-richtext) |
| 排版、绘制与命中 | [typeset](../../crates/folio-typeset) · [render](../../crates/folio-render) · [cpui](../../crates/folio-cpui) · [组件指南](cpui.md) · [emoji](../../crates/folio-emoji) |
| 文件预览与检索 | [preview](../../crates/folio-preview) · [syntax](../../crates/folio-syntax) · [search](../../crates/folio-search) |
| 保存、监听与远端访问 | [backend](../../crates/folio-backend) · [watch](../../crates/folio-watch) · [server](../../crates/folio-server) · [pty](../../crates/folio-pty) |
| 配置、翻译与扩展 | [config](../../crates/folio-config) · [theme](../../crates/folio-theme) · [i18n](../../crates/folio-i18n) · [ext](../../crates/folio-ext) · [plugin](../../crates/folio-plugin) · [lsp](../../crates/folio-lsp) |
| 桌面和浏览器入口 | [folio](../../crates/folio) · [app](../../crates/folio-app) · [web](../../crates/folio-web) |
| 构建、版本与更新 | [xtask](../../xtask) · [version](../../crates/folio-version) · [update](../../crates/folio-update) |

<a id="build"></a>

## 构建开发版

先安装 rustup。Cargo 在仓库内使用[指定的工具链](../../rust-toolchain.toml)。macOS 需要 Xcode Command Line Tools，Windows 需要 MSVC C++ 构建工具和 Windows SDK，Linux 需要 C/C++ 工具链和链接器。Ubuntu 上的 CI 还会安装 `zsh`、`fish`、`fonts-dejavu-core`、`fonts-noto-cjk` 和 `lld`，用于终端与字体相关测试。

```sh
cargo build --locked -p folio -p folio-pty
cargo run --locked -p folio -- --version
cargo run --locked -p folio -- --new-instance crates/folio-web/assets/zh-CN
```

最后一条命令打开浏览器演示使用的中文笔记。测试改写或删除时请使用临时副本。`--new-instance` 只负责另开进程。macOS 可用 `cargo xtask dev --once` 启动隔离的开发版，省略 `--once` 会在代码变更后重新构建。

### 隔离测试

为兼容已有配置，Folio 沿用 `PLINTH_*` 目录变量。手动测试先清空继承的 `PLINTH_CONFIG_PATH`、`PLINTH_LOCK_DIR` 和 `PLINTH_{CONFIG,STATE,CACHE,LOGS,RUNTIME}_DIR`，再把 `PLINTH_DATA_ROOT` 指向专用空目录，用 `target/debug/folio config path` 核对实际路径。各层覆盖优先于总根目录，Data 与 State 共用 `state/`。Windows 便携版与系统默认路径的优先级更低。详见[目录解析](../../crates/folio-config/src/files.rs)。

### 用户数据与外部访问

- 通过 `folio_backend::fs` 访问文件，远端失败不能回退到同名本机路径。用 `fs::save` 在写入前复核版本，测试硬链接、并发写入和断电恢复。扫描遵守忽略规则，跳过云盘占位文件，限制单篇大小，保留非 UTF-8 解码并报告截断。
- 用 `folio_config::files::canonicalize` 核对本地资源位于授权范围内，覆盖符号链接逃逸。共享配置和笔记不能授权执行命令、读写其他目录或联网。Unix 私有目录和文件分别用 `0700` 和 `0600`，临时文件独占创建。
- 复用 `web::curl` 的代理和平台设置。文档 URL 和每次重定向均须校验目标，限制大小和超时，编码请求参数。安装包要求 HTTPS 和完整性校验，提权前复核。Windows 覆盖 `USERPROFILE`、盘符和无窗口子进程。
- 协议使用规定时区，界面使用本地时间。用官方测试向量和非 UTC 时区验证外部协议，记录真机结果。明确处理非有限数值，浮点排序用 `total_cmp`。在例外处说明原因并补回归测试。

## 复现与回归

先确认谁发起操作、允许的范围和失败时保留的数据。应用异步结果前重新核对对象、版本、范围与权限。

区分原件、恢复副本和缓存。无法兑现恢复承诺时保留原件，永久删除须单独确认。移动不能覆盖后来出现的目标。批量写入按工作区持锁，重新检查文件版本，逐项说明扫描不完整、成功和跳过的原因。测试用临时配置、状态、锁和工作区，失败后检查原始字节、恢复路径和用户提示。可重复的检查优先写进测试、Clippy 或 xtask。

修复前先让旧实现暴露问题。上面的段首换行示例可以单独运行。

```sh
cargo test --locked -p folio-richtext --lib m1_11_repeated_enter_and_backspace_at_paragraph_start_lf_and_crlf
```

先确认输出中确实运行了一项测试，再按改动范围补充检查。

| 改动 | 重点核对 | 入口 |
| --- | --- | --- |
| Markdown 与输入 | 分别用 LF、CRLF 核对文本、光标、选区和撤销。输入法还要覆盖组字、提交和取消。 | 在 Bash 中执行 `cargo xtask markdown --quick` · [内核测试](../../crates/folio-richtext/tests/coverage_matrix) · [按键回放](../../crates/folio-app/src/app/snapshot/preview/replay.rs) |
| 文件操作 | 模拟写入失败、并发修改和扫描中断，检查原件与恢复副本。涉及多个入口时同时走 GUI 和 CLI。 | [保存](../../crates/folio-backend/src/fs/save.rs) · [工作区锁](../../crates/folio-config/src/workspace.rs) |
| 界面文案 | 同步更新[简体中文](../../crates/folio-i18n/locales/zh-CN)和[英文](../../crates/folio-i18n/locales/en-US) Fluent 词条，检查两种语言下的窄窗口。 | `cargo xtask language-packs check` · `python3 -B xtask/scripts/test-language-packs.py` |
| 菜单与标签 | 检查宽窄窗口、深浅色、键盘导航、标签拖放和窗口按钮。记录显示缩放和辅助功能设置。 | [液态玻璃控件](glass.md) · [菜单测试](../../crates/folio-app/src/app/snapshot/input/menu_bar.rs) |
| 主题与插件 | 验证浅色和深色外观、缺字回退以及无效安装包。 | [主题样本](../../crates/folio-theme/testdata) · [插件样本](../../crates/folio-plugin/testdata) |
| Web 编辑器 | 改动共用模块或编译时嵌入的样文后，检查浏览器目标。 | 先运行 `rustup target add wasm32-unknown-unknown`，再运行 `cargo check --locked -p folio-web --target wasm32-unknown-unknown` |
| 性能 | 固定设备和样本，记录刷新率、构建方式与操作顺序，在同一台机器上复测。 | `cargo xtask bench` · [测量方法](../../release/README.md#writing-performance) |

在 macOS 和 Linux 上，`cargo xtask test` 根据相对 HEAD 的改动选择相关包和下游依赖。提交后可用 `cargo xtask test --base HEAD^` 检查最近一次提交。Unix 本地套接字有路径长度限制，测试时尽量使用较短的临时目录。

<details>
<summary><strong>修改工作区依赖或跨包测试样本</strong></summary>

[xtask](../../xtask/src/dev.rs) 检查工作区的依赖方向。跨包读取的样本需要登记到[输入清单](../../xtask/embedded-inputs.txt)，并在[共用用例](../../xtask/tests/affected-inputs.json)里标明直接读者。调整包识别逻辑时，用[依赖工作区清单](../../xtask/tests/dependency-workspace.json)核对两个检查入口。

```sh
cargo test --locked -p xtask dev::tests::metadata
cargo test --locked -p xtask dev::tests::inputs
python3 -B xtask/scripts/affected-crates.py --self-test
```

两个 Rust 测试模块在 Unix 上运行。增量检查会覆盖样本所属 crate、登记的读取方和下游依赖。遇到已移除的 crate 或失效的读取方时会退回全量测试。

Unix 上可用 `cargo xtask check-save-failures` 在临时目录验证写入中断。`cargo xtask check-data-compat` 默认验证 `v0.1.4` → 已提交的 `HEAD` → `v0.1.4`。若要在提交前用四个 Folio 版本验证暂存区，请先确认本地已有对应标签，再运行以下命令。

```sh
cargo xtask check-data-compat --staged --from v0.1.1 v0.1.2 v0.1.3 v0.1.4
```

每个标签使用独立的临时数据，检查草稿、笔记原文、本机历史和配置。命令输出的候选目录树编号可与 `git write-tree` 核对。未暂存的修改不参与验证。本地已有对应标签时，仍可用 `--from` 指定上游旧版 `v0.0.8`、`v0.0.11` 和 `v0.1.0-beta.7`。

</details>

## 提交前检查

根据变更范围运行相关检查。各平台任务见 [CI](../../.github/workflows/ci.yml)。macOS 和 Linux 的完整本地检查如下。

```sh
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo xtask test --all
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps
node release/common/check-release.mjs
node --test release/tests/*.test.mjs
```

Windows 测试使用 `cargo test --locked --workspace --no-fail-fast`。PowerShell 下先单独设置 `$env:RUSTDOCFLAGS = "-D warnings"`，再运行 Cargo 文档命令。修改 macOS 原生接口时，说明 Apple 芯片与 Intel 两种架构各自的验证情况。实验模块另跑 `cargo test --locked -p folio-app --features experimental-modules --lib`。

<a id="pull-request-review"></a>

## 提交与评审

标题遵循 Conventional Commits，使用可打印 ASCII 和英文祈使句，例如 `fix(markdown): preserve blank lines when splitting a paragraph`。PR 以 `main` 为目标，在 **Change** 一栏链接讨论过范围的 Issue。小修复和文档改动如已有相关 Issue，也请附上链接。

按照 [PR 模板](../../.github/pull_request_template.md)写明原来的表现、期望结果和验证方式。界面变化附前后截图。涉及用户文件时，说明操作中断后各文件的位置、用户能看到什么，以及如何恢复。分别列出已验证、跳过和受阻的平台。

合并后先检查 `git status` 和 `git worktree list`，确认工作已合入，再清理任务分支。工作树中有未提交文件时，先保留工作树。

版本号只在发布时修改根目录的 [VERSION](../../VERSION)。格式或行为变化时同步更新相应的行为测试、[Schema](../schemas)或[隐私说明](privacy.md)。第三方署名维护在 [NOTICE](../../NOTICE)，项目许可见 [LICENSE](../../LICENSE)。

## 协作与发布

在新克隆的仓库中，可用 `git config core.hooksPath .githooks` 启用本地检查。提交前检查格式和版本声明，推送前检查待推送分支的提交标题。PR 使用只读权限。标记为「可供评审」后运行相关测试，维护者可加 `ci: full` 标签运行完整矩阵。

Folio 采用 [GPL-3.0-or-later](../../LICENSE)。提交前确认你有权按该许可贡献改动，并在 [NOTICE](../../NOTICE) 中保留第三方署名和原始许可。

[Folio 发布工作流](../../.github/workflows/folio-release.yml)核验 `main` 上指定的提交，为[手动下载的安装包](https://github.com/xjfyt/Folio/releases)创建版本标签。为兼容旧版，保留平台标识、历史签名和已有更新源。Folio 的安装包不启用 Plinth 更新源。请勿手工推送标签、镜像推送或覆盖已发布的版本。构建与验证步骤见[发布手册](../../release/README.md)。发布时分别记录源码、构建、公开分发和实际升级的结果，包括跳过和受阻项。

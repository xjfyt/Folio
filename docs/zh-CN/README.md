<h1 align="center"><img src="../../.github/assets/brand/folio.svg" alt="Folio" width="228" /></h1>

<p align="center">
  <b>用 Rust 编写的本地优先 Markdown 编辑器，支持 macOS、Windows 和 Linux。</b><br />
  在排版后的页面上直接写作，随时切回源码。笔记保存在你选择的文件夹里，仍然是普通的 <code>.md</code> 文件。
</p>

<p align="center">
  <a href="../../README.md">English</a> · 简体中文
</p>

<p align="center">
  <a href="https://github.com/xjfyt/Folio">项目主页</a> ·
  <a href="https://github.com/xjfyt/Folio/releases/latest">下载最新版</a> ·
  <a href="https://github.com/xjfyt/Folio/issues">问题反馈</a>
</p>

<p align="center">
  <a href="https://github.com/xjfyt/Folio/releases/latest"><img src="../../.github/assets/download-zh.svg" alt="下载 Folio" width="208" /></a>
</p>

<p align="center">
  <a href="../../LICENSE"><img alt="GPL-3.0-or-later" src="https://img.shields.io/badge/License-GPL--3.0--or--later-415CFE" /></a>
  <img alt="原生渲染" src="https://img.shields.io/badge/Rust-Native-b7410e" />
  <img alt="支持平台" src="https://img.shields.io/badge/Platforms-macOS%20%7C%20Linux%20%7C%20Windows-555" />
</p>

<p align="center">
  <a href="#为什么选择-folio">为什么选择 Folio</a> ·
  <a href="#核心功能">核心功能</a> ·
  <a href="#性能实测">性能实测</a> ·
  <a href="#快速开始">快速开始</a> ·
  <a href="#许可证与致谢">许可证</a>
</p>

<p align="center">
  <img src="../../.github/assets/folio-windows-files.png" width="100%" alt="Folio 的 Windows 布局，包含菜单、文档标签、侧栏和 Markdown 编辑区。" />
</p>

## 为什么选择 Folio

启动后可直接在空白文稿里写作。上次若有未保存的草稿，Folio 会优先恢复。双击 Markdown 文件可直接打开文稿。Folio 在本地解析 Markdown、排版并绘制文字，桌面编辑器无需 WebView。实时排版、源码和分屏预览使用同一份文档。切换视图后，仍可以撤销刚才的编辑。

开发版默认采用[单行书签与液态玻璃控件](glass.md)。短线标出当前标签。空间足够时，标签和菜单共用一行。窗口较窄时，标签移到第二行。macOS 沿用系统菜单栏。

Folio 保留你选过的标签样式。如果没有手动选择，且主题指定了胶囊标签，Folio 会沿用胶囊样式。要切换到新样式，请选择 **设置 → 界面与动效 → 标签页与图标 → 标签样式 → 单行书签**。

编辑区底部左侧可折叠侧栏、切换源码，右下角常驻字数统计，鼠标靠近时显示拼写检查。

## 核心功能

### 在排版页面上修改原文

把光标移进加粗的词，直接修改显示出来的 Markdown 标记。光标移开后，文字恢复排版。文章顶部的 YAML 属性可以折叠，侧边大纲可以直接跳转到标题。公式和 Mermaid 图表都能离线显示。

用 Folio 打开[《泛音列、纯律与十二平均律》](../../crates/folio-web/assets/zh-CN/泛音列、纯律与十二平均律.md)，试着编辑行内公式和独立公式，查看本地插图。

### 浏览文件和大纲

按 **Ctrl+O** 或使用「文件」菜单，可以一次选中多篇文稿。「文件」页只显示打开的文稿，悬停可关闭，右键可查看文件操作。按 **Ctrl+P** 快速查找文件，切换到「大纲」可跳转到当前文章的标题。

把鼠标移到侧栏底部，点击「打开文件夹…」，也可以直接拖入文件夹。点击子目录可原地展开或收起，其他分支保持原状。点击根目录右侧的 × 返回文稿列表，已打开的文件会保留。

![Folio 目录树中展开的多层文件夹与当前文稿](../../.github/assets/document-tree.png)

### 把参考资料放在笔记旁边

新建 Markdown 文稿即可粘贴图片。首次保存时，Folio 会按图片设置复制文件并改写链接。要生成可编辑的 Word 文件，请选择 **文件 → 导出 → 导出为 Word 文档 (.docx)**。此功能无需安装 Pandoc。导出时不会下载远程图片，无法嵌入的图片会显示替代文字。

打开[录音室笔记](../../crates/folio-web/assets/zh-CN)，试着把 [JSON 接线表](../../crates/folio-web/assets/zh-CN/studio-rig-routing.json) 展开成关系图。还可以查看图片、SVG、CSV、XLSX、DOCX、PDF 等资料。可用的预览格式取决于平台。

## 性能实测

用 `cargo xtask bench 20 --record target/reference.jsonl` 记录本机的启动时间、首次输入、滚动和内存使用情况。比较两个版本时，请保持设备、显示器、缩放和样本一致。详见[写作性能测量](../../release/README.md#writing-performance)。

## 快速开始

登录 GitHub，从 [Folio 发布页](https://github.com/xjfyt/Folio/releases/latest) 选择系统和架构对应的包，已发布的功能以该版本的更新说明为准。Windows 提供中文 EXE、MSI 和便携 ZIP，macOS 提供 DMG 和 ZIP，Linux 提供 AppImage、DEB、RPM 和 tar.gz。Web ZIP 提供 WebAssembly 库，入口为 `folio_web.js`。Windows 包未签名，macOS 采用临时签名且未经公证。可用 SHA256SUMS.txt 核对文件。

Windows 安装版支持在桌面或文件夹空白处右键选择 **新建 → Markdown 文档**。若系统已有打开方式或新建模板，Folio 会保留它们，菜单名称和文件内容可能随原设置变化。没有关联时，安装程序会注册 Folio。Windows 若询问打开方式，请选择 Folio。

[手动升级](upgrade.md)前请保存文稿并退出 Folio，沿用原有的安装方式。Folio 保留旧版数据路径，以便继续读取设置、草稿和本机历史。

### 从源码运行

安装 rustup 和平台开发工具后，在仓库根目录运行以下命令。项目固定了 [Rust 工具链](../../rust-toolchain.toml)。内置终端需要与桌面程序同目录的 `folio-pty`。

```sh
cargo build --locked -p folio -p folio-pty
cargo run --locked -p folio -- --version
cargo run --locked -p folio -- --new-instance crates/folio-web/assets/zh-CN
```

### 命令行

使用 `Folio --help` 查看命令。macOS 可在「设置 → 通用」中安装启动命令。源码构建后可用 `target/debug/folio`。让其他编辑器或 AI 助手直接打开同一个文件夹即可。外部工具修改文件前先保存当前笔记，遇到冲突时核对双方的改动。

```sh
Folio
Folio open notes/draft.md:12:3
Folio open "My Notes"
Folio config path
Folio mv --dry-run notes/Old.md archive/New.md
Folio mv notes/Old.md archive/New.md
```

行列从 1 开始。移动前保存笔记，在包含源文件和目标路径的目录中预演，核对将改写的链接。移动不会覆盖目标。被忽略的笔记、指向不明确的双链和扫描后发生变化的文件会跳过改写。重试前先检查移动是否已完成。用 `Folio -- mv` 打开名为 `mv` 的文件。

### 参与开发

Folio 在 [xjfyt/Folio](https://github.com/xjfyt/Folio) 独立开发和维护。项目维护者负责规划功能、评审改动和发布版本。请在这里提交 [Issue](https://github.com/xjfyt/Folio/issues/new/choose)，Pull Request 以 `main` 为目标。报告编辑问题时，附上最小示例、起始光标位置和按键顺序。请用虚构内容替代私人笔记。安全问题请走[私密报告渠道](../../.github/SECURITY.md)。

[贡献指南](CONTRIBUTING.md) · [界面组件](cpui.md) · [构建与发布](../../release/README.md) · [隐私说明](privacy.md) · [升级指南](upgrade.md) · [更新日志](../changelog/zh-CN.md)

## 许可证与致谢

Folio 采用 [GNU GPL 第 3 版或后续版本](../../LICENSE)（`GPL-3.0-or-later`）。上游历史发行版沿用各自随附的许可，包括 [Plinth v0.0.8 的 Apache-2.0](https://github.com/DEEIX-AI/plinth/blob/v0.0.8/LICENSE)。Folio 基于 [Plinth](https://github.com/DEEIX-AI/plinth)，后者最初基于 [Winc](https://github.com/DEEIX-AI/Winc) 开发，上游和第三方声明见 [NOTICE](../../NOTICE)。

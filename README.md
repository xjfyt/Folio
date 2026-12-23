<h1 align="center">Folio</h1>

<p align="center">
  <b>A local-first Markdown editor for macOS, Windows and Linux, built in Rust.</b><br />
  Write on the typeset page or switch to source at any time. Your notes stay in the folder you choose as ordinary <code>.md</code> files.
</p>

<p align="center">
  English · <a href="./docs/zh-CN/README.md">简体中文</a>
</p>

**Folio** is xjfyt’s fork of [DEEIX-AI/plinth](https://github.com/DEEIX-AI/plinth). Download this fork’s builds from [Folio releases](https://github.com/xjfyt/Folio/releases/latest). The upstream website and release page distribute the original edition only. The document list and folder tree screenshots show Folio. Other examples show the upstream project.

<p align="center">
  <a href="https://plinthwrite.com">Upstream website</a> ·
  <a href="https://docs.plinthwrite.com/docs">Docs</a> ·
  <a href="https://github.com/DEEIX-AI/plinth/releases/latest">Upstream releases</a> ·
  <a href="https://x.com/Loosand12345">X</a> ·
  <a href="mailto:contact@plinthwrite.com">Contact upstream</a>
</p>

<p align="center">
  <a href="https://github.com/xjfyt/Folio/releases/latest"><img src="./.github/assets/download-en.svg" alt="Download Folio" width="208" /></a>
</p>

<p align="center">
  <a href="./LICENSE"><img alt="GPL-3.0-or-later" src="https://img.shields.io/badge/License-GPL--3.0--or--later-415CFE" /></a>
  <img alt="Native rendering" src="https://img.shields.io/badge/Rust-Native-b7410e" />
  <img alt="Platforms" src="https://img.shields.io/badge/Platforms-macOS%20%7C%20Linux%20%7C%20Windows-555" />
</p>

<p align="center">
  <a href="#why-folio">Why Folio</a> ·
  <a href="#features">Features</a> ·
  <a href="#performance">Performance</a> ·
  <a href="#get-started">Get Started</a> ·
  <a href="#license--attribution">License</a>
</p>

<p align="center">
  <img src="./.github/assets/plinth-windows-files.png" width="100%" alt="Folio on Windows with three open files in the sidebar and a Markdown document with a quote, table and code block." />
</p>

## Why Folio

Launch Folio to start a blank document. If you left unsaved drafts, Folio recovers them first. Double-click a Markdown file to open it directly. Folio parses Markdown, lays out text and draws the page locally without a WebView. The live editor, source view and split preview share one document and undo history.

The menu bar, tabs and motion effects are on by default. Use the controls at the bottom left to toggle the sidebar and source view. The word count stays visible at the bottom right. Move the pointer there to reveal spell check.

## Features

### Edit the text on the page

Move the caret into a bold phrase to reveal its Markdown markers. Move away to see the formatted result. Collapse the YAML properties, jump to a heading in the outline, and work with formulas and Mermaid diagrams offline.

<p align="center">
  <img src="./.github/assets/readme-write.webp" width="100%" alt="Plinth rendering display LaTeX align equations and a native Mermaid sequence diagram directly inside a Markdown note with zero browser runtime." />
</p>

### Browse files and headings

Press **Ctrl+O** or use the **File** menu to select one or more documents on Windows. **Files** lists open documents. Hover to close a file or right-click for more actions. Press **Ctrl+P** to find a file or switch to **Outline** to jump to a heading.

Move the pointer to the bottom of the sidebar and choose **Open Folder…**, or drag a folder into the window. Click a folder to expand or collapse it in place. Other branches stay open. Click × beside the root folder to return to your open documents.

![Folio showing nested folders and the active document](./.github/assets/document-tree.png)

### Keep reference material beside your notes

Paste images directly into a new Markdown draft. On the first save, Folio copies the images and updates links according to your preferences. Choose **File → Export → Export as Word (.docx)** to create an editable document without Pandoc. The exporter skips remote downloads and uses alt text for images it cannot embed.

Open the [studio notebook](crates/plinth-web/assets/en) and explore the [JSON routing graph](crates/plinth-web/assets/en/studio-rig-routing.json). You can also preview images, SVG, CSV, XLSX, DOCX and PDF files. Format support varies by platform.

<p align="center">
  <img src="./.github/assets/readme-reference.webp" width="100%" alt="Plinth displaying plinth-config.json as an interactive, zoomable JSON node graph beside the workspace tree." />
</p>

## Performance

Run `cargo xtask bench 20 --record target/reference.jsonl` to measure startup, first input, scrolling and memory use locally. Keep the machine, display, scaling and samples fixed when comparing builds. See [Writing performance](release/README.md#writing-performance).

## Get Started

Sign in to GitHub and choose your system and architecture on the [Folio release page](https://github.com/xjfyt/Folio/releases/latest). Windows offers EXE, MSI and portable ZIP packages. macOS offers DMG and ZIP files. Linux offers AppImage, DEB, RPM and tar.gz files. The web ZIP contains a WebAssembly library. Windows installers are unsigned and the macOS app is ad hoc signed without notarization. Use SHA256SUMS.txt to check the downloads.

On Windows, right-click the desktop or a folder background and choose **New → Markdown Document**. The installer preserves existing handlers and templates, so the menu label and initial content may vary. It registers Folio for unassociated `.md` files. If Windows asks which app to use, select Folio.

Save and quit Folio before upgrading. Use `-setup.exe` for per-user installations and `.msi` for all users. They upgrade separately. Fresh installs default to a `Folio` folder and upgrades retain the original location. Reopening the same installed MSI starts maintenance mode.

### Build from source

Install rustup and your platform's build tools. Run the following commands at the repository root using the [pinned toolchain](rust-toolchain.toml). Keep the `plinth-pty` helper beside the desktop binary for the integrated terminal.

```sh
cargo build --locked -p plinth -p plinth-pty
cargo run --locked -p plinth -- --version
cargo run --locked -p plinth -- --new-instance crates/plinth-web/assets/en
```

### Command line

Run `plinth --help` to see the available commands. On macOS, install **Launcher Command (plinth)** in **Settings → General**. For a source build, use `target/debug/plinth`. Other editors and AI assistants can open the same folder directly. Save pending edits before an external tool changes a note and review any conflicts in Folio.

```sh
plinth
plinth open notes/draft.md:12:3
plinth open "My Notes"
plinth config path
plinth mv --dry-run notes/Old.md archive/New.md
plinth mv notes/Old.md archive/New.md
```

Line and column numbers start at 1. Save your notes and preview the move from a folder containing both paths before updating links. Moves preserve existing destinations. Rewrites skip ignored notes, ambiguous wiki links and files changed since the scan. Check whether the move completed before retrying. Use `plinth -- mv` to open a file named `mv`.

### Contribute

[Issues](https://github.com/DEEIX-AI/plinth/issues/new/choose) and pull requests are welcome. For editing bugs, include a short example, the starting caret position and the keystrokes. Replace personal notes with synthetic text. Report security issues [privately](.github/SECURITY.md).

[Contributing](.github/CONTRIBUTING.md) · [Builds and releases](release/README.md) · [Privacy](docs/privacy.md) · [Changelog](docs/changelog/en.md)

## License & Attribution

Folio is licensed under the [GNU GPL version 3 or later](LICENSE) (`GPL-3.0-or-later`). Earlier releases retain their original terms, including [Apache-2.0 for v0.0.8](https://github.com/DEEIX-AI/plinth/blob/v0.0.8/LICENSE). Plinth began as a derivative of [Winc](https://github.com/DEEIX-AI/Winc). See [NOTICE](NOTICE) for upstream and third-party credits.

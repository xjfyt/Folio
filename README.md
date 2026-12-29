<h1 align="center"><img src="./.github/assets/brand/folio.svg" alt="Folio" width="228" /></h1>

<p align="center">
  <b>A local-first Markdown editor for macOS, Windows and Linux, built in Rust.</b><br />
  Write on the typeset page or switch to source at any time. Your notes stay in the folder you choose as ordinary <code>.md</code> files.
</p>

<p align="center">
  English · <a href="./docs/zh-CN/README.md">简体中文</a>
</p>

<p align="center">
  <a href="https://github.com/xjfyt/Folio">Project home</a> ·
  <a href="https://github.com/xjfyt/Folio/releases/latest">Download Folio</a> ·
  <a href="https://github.com/xjfyt/Folio/issues">Issues</a>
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
  <img src="./.github/assets/folio-windows-files.png" width="100%" alt="Folio’s Windows layout showing the menu, document tabs, sidebar and Markdown editor." />
</p>

## Why Folio

Launch Folio to start a blank document. If you left unsaved drafts, Folio recovers them first. Double-click a Markdown file to open it directly. Folio parses Markdown, lays out text and draws the page locally without a WebView. The live editor, source view and split preview share one document and undo history.

The development build defaults to [Bookmarks](docs/glass.md). A short underline marks the active tab. Glass controls and tabs share the menu row when space allows. In narrower windows, tabs move to a second row. On macOS the menu stays in the system menu bar.

Folio keeps your saved tab style. If your theme requests pills and you have no saved preference, Folio uses pills. To switch, choose **Settings → Interface & Motion → Tabs & Icons → Tab Style → Bookmarks**.

Use the controls at the bottom left to toggle the sidebar and source view. The word count stays visible at the bottom right. Move the pointer there to reveal spell check.

## Features

### Edit the text on the page

Move the caret into a bold phrase to reveal its Markdown markers. Move away to see the formatted result. Collapse the YAML properties, jump to a heading in the outline, and work with formulas and Mermaid diagrams offline.

Open [Harmonic Series & Temperament](crates/folio-web/assets/en/Harmonic%20Series%20%26%20Temperament.md) in Folio to try inline math, display equations and local diagrams.

### Browse files and headings

Press **Ctrl+O** or use the **File** menu to select one or more documents on Windows. **Files** lists open documents. Hover to close a file or right-click for more actions. Press **Ctrl+P** to find a file or switch to **Outline** to jump to a heading.

Move the pointer to the bottom of the sidebar and choose **Open Folder…**, or drag a folder into the window. Click a folder to expand or collapse it in place. Other branches stay open. Click × beside the root folder to return to your open documents.

![Folio showing nested folders and the active document](./.github/assets/document-tree.png)

### Keep reference material beside your notes

Paste images directly into a new Markdown draft. On the first save, Folio copies the images and updates links according to your preferences. Choose **File → Export → Export as Word (.docx)** to create an editable document without Pandoc. The exporter skips remote downloads and uses alt text for images it cannot embed.

Open the [studio notebook](crates/folio-web/assets/en) and explore the [JSON routing graph](crates/folio-web/assets/en/studio-rig-routing.json). You can also preview images, SVG, CSV, XLSX, DOCX and PDF files. Format support varies by platform.

## Performance

Run `cargo xtask bench 20 --record target/reference.jsonl` to measure startup, first input, scrolling and memory use locally. Keep the machine, display, scaling and samples fixed when comparing builds. See [Writing performance](release/README.md#writing-performance).

## Get Started

Sign in to GitHub and choose your system and architecture on the [Folio release page](https://github.com/xjfyt/Folio/releases/latest). The release notes describe what ships in that version. Windows offers EXE, MSI and portable ZIP packages. macOS offers DMG and ZIP files. Linux offers AppImage, DEB, RPM and tar.gz files. The web ZIP contains a WebAssembly library with the entry point `folio_web.js`. Windows installers are unsigned and the macOS app is ad hoc signed without notarization. Use SHA256SUMS.txt to check the downloads.

On Windows, right-click the desktop or a folder background and choose **New → Markdown Document**. The installer preserves existing handlers and templates, so the menu label and initial content may vary. It registers Folio for unassociated `.md` files. If Windows asks which app to use, select Folio.

For [manual upgrades](docs/upgrade.md), save your work, quit Folio and use the same package type as before. Folio keeps the legacy data paths so it can find your settings, drafts and local history.

### Build from source

Install rustup and your platform's build tools. Run the following commands at the repository root using the [pinned toolchain](rust-toolchain.toml). Keep the `folio-pty` helper beside the desktop binary for the integrated terminal.

```sh
cargo build --locked -p folio -p folio-pty
cargo run --locked -p folio -- --version
cargo run --locked -p folio -- --new-instance crates/folio-web/assets/en
```

### Command line

Run `Folio --help` to see the available commands. On macOS, install **Launcher Command (Folio)** in **Settings → General**. For a source build, use `target/debug/folio`. Other editors and AI assistants can open the same folder directly. Save pending edits before an external tool changes a note and review any conflicts in Folio.

```sh
Folio
Folio open notes/draft.md:12:3
Folio open "My Notes"
Folio config path
Folio mv --dry-run notes/Old.md archive/New.md
Folio mv notes/Old.md archive/New.md
```

Line and column numbers start at 1. Save your notes and preview the move from a folder containing both paths before updating links. Moves preserve existing destinations. Rewrites skip ignored notes, ambiguous wiki links and files changed since the scan. Check whether the move completed before retrying. Use `Folio -- mv` to open a file named `mv`.

### Contribute

Folio is independently developed and maintained in [xjfyt/Folio](https://github.com/xjfyt/Folio). Its maintainers decide the roadmap, review changes and publish releases here. File [issues](https://github.com/xjfyt/Folio/issues/new/choose) in this repository and target `main` for pull requests. For editing bugs, include a short example, the starting caret position and the keystrokes. Replace personal notes with synthetic text. Report security issues [privately](.github/SECURITY.md).

[Contributing](.github/CONTRIBUTING.md) · [Builds and releases](release/README.md) · [Privacy](docs/privacy.md) · [Upgrades](docs/upgrade.md) · [Changelog](docs/changelog/en.md)

## License & Attribution

Folio is licensed under the [GNU GPL version 3 or later](LICENSE) (`GPL-3.0-or-later`). Earlier upstream releases retain their original terms, including [Apache-2.0 for Plinth v0.0.8](https://github.com/DEEIX-AI/plinth/blob/v0.0.8/LICENSE). Folio is based on [Plinth](https://github.com/DEEIX-AI/plinth), which began as a derivative of [Winc](https://github.com/DEEIX-AI/Winc). See [NOTICE](NOTICE) for upstream and third-party credits.

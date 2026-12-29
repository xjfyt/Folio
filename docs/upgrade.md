# Upgrade Folio

[简体中文](zh-CN/upgrade.md) · [Overview](../README.md) · [Changelog](changelog/en.md)

Folio publishes its own builds. Download updates manually from [xjfyt/Folio releases](https://github.com/xjfyt/Folio/releases). These packages leave the Plinth update feeds disabled. Check the application name and repository when comparing versions.

## Before upgrading

1. Note your version in **Settings → About**, the system architecture and the package type. Save your documents and quit Folio.
2. Back up your notes and the local data you want to keep. Run `Folio config path` to locate the configuration file. Drafts and local history may be stored separately. See [Local storage](privacy.md#local-storage). Keep backups private as they may contain note text.
3. Download the matching package and `SHA256SUMS.txt` from the same release. Compare the package's SHA-256 digest with the entry for its exact filename. If they differ, stop and double-check the source and version.

## Match your existing installation

| Package | How to upgrade |
| --- | --- |
| Windows installer | Use `-setup.exe` per user or `.msi` for all users. They upgrade separately. The default folder is `Folio`. Upgrades preserve custom paths. Rerunning the same MSI version starts maintenance mode. |
| Windows portable ZIP | Extract into a new folder. Copy your previous `data` folder beside the new executable before first launch and keep the original. Back up both copies if there is already user data at the destination. |
| Windows Scoop | Use your existing Scoop installation. The manifest persists the `data` folder. |
| macOS | Choose the Apple silicon or Intel DMG or ZIP. Install the `Folio.app` from the mounted image or extracted folder in its previous location. |
| Linux | Use your package manager for DEB or RPM. For AppImage, replace the file after quitting and check its executable permission. For tar.gz, extract into a new directory and keep `Folio` and `Folio-pty` together. |

Windows installers are unsigned. The macOS app is ad hoc signed without Apple notarization. If a system prompt seems unexpected, check the package source before proceeding.

## After upgrading

Reopen Folio and verify the version in **Settings → About**. Check recent workspaces, documents, drafts, history and preferences. Windows uses `Folio.exe` and `Folio-pty.exe`. If an old taskbar pin stops working, pin Folio again from Start.

Folio retains platform IDs, `Plinth` or `plinth` data directories and the `.plinth` folder in workspaces for compatibility. Leave these names in place. If you have another installation that shares these paths, check which directories it uses and avoid concurrent writes.

If settings or drafts appear to be missing, quit Folio and preserve the originals and backups. Check the installation type and storage locations. [Report problems to Folio](https://github.com/xjfyt/Folio/issues/new/choose) with the previous and new versions, OS, architecture and package type. Redact private details and real file paths.

Maintainers can refer to the [release guide](../release/README.md) and [compatibility checks](../.github/CONTRIBUTING.md#test-the-behavior-you-changed). The [Plinth signing archive in Chinese](zh-CN/plinth-upgrade-history.md) records historical behavior of the original project.

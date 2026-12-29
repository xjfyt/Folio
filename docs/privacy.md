# Privacy and feedback

[简体中文](zh-CN/privacy.md)

Folio opens your existing folders. Your notes remain ordinary Markdown files on disk. The app also
keeps settings, recent files, recovery copies and crash logs locally. Folio includes no built-in telemetry,
usage analytics or automatic crash reporting. You choose which diagnostic details to include in a feedback report.

## When Folio connects to the network

- [Folio releases](https://github.com/xjfyt/Folio/releases) use [manual upgrades](upgrade.md) and ship without Plinth update feeds. If you use a custom build with an update source, you can turn off automatic checks in Settings or set `"update": {"autoCheck": false}` in your user configuration.
- Markdown previews load remote images by default. The image host receives a request when the image is downloaded. Set `"markdown": {"remoteImages": false}` in your user configuration to disable these downloads.
- Opening or refreshing the online extension catalog can fetch an index from [DEEIX-AI/plinth-extensions](https://github.com/DEEIX-AI/plinth-extensions), a separate project. Search filters run locally. Downloading an extension or font contacts its download host. Built-in languages work offline. Folio development and releases are managed independently of the catalog.
- In builds that support workspace sync, syncing a folder sends files to the service you configure.
- Opening an external link, importing an article, or choosing a remote Git or SSH operation can contact the relevant service. In-app release notes are bundled with the app and can be read offline.

Merge these keys into your existing `config.json` so your other settings are preserved. Its usual
location is `~/Library/Application Support/Plinth` on macOS, `%APPDATA%\Plinth` on Windows, or
`~/.config/plinth` on Linux (`$XDG_CONFIG_HOME/plinth` if set). On a case-sensitive Mac, Folio continues to use the old lowercase folder if it is the only one present.

## Local storage

Folio keeps the original `Plinth` and `plinth` directory names so upgrades can find your settings, recovery copies and local history. Run `Folio config path` to check your configuration location. If you also use Plinth, the two installations can share data paths. For separate test data, see [test isolation](../.github/CONTRIBUTING.md#test-isolation).

| Platform | Recovery copies and local history | Image cache | Crash logs |
| --- | --- | --- | --- |
| macOS | `~/Library/Application Support/Plinth` | `~/Library/Caches/io.github.loosand.plinth` | `~/Library/Logs/Plinth` |
| Windows | `%LOCALAPPDATA%\Plinth` | `%LOCALAPPDATA%\Plinth\Cache` | `%LOCALAPPDATA%\Plinth\Logs` |
| Linux | `$XDG_STATE_HOME/plinth` | `$XDG_CACHE_HOME/plinth` | `$XDG_STATE_HOME/plinth/logs` |

Linux defaults to `~/.local/state` and `~/.cache`. The Windows portable ZIP keeps these files beside the executable under `data`. New portable settings go in `data\config`. Existing flat installations keep their settings and recovery copies directly under `data`.

On Linux, downloaded and imported fonts and custom tags live in `$XDG_DATA_HOME/plinth/fonts` (by default `~/.local/share/plinth/fonts`). If only the older `$XDG_STATE_HOME/plinth/fonts` directory exists, Folio continues to use it.

Recovery copies, discarded drafts and local history can contain note text. Workspace locks use the system runtime or temporary directory by default. Upgrading leaves old files in place.

## Reporting a problem

Use [GitHub Issues](https://github.com/xjfyt/Folio/issues/new/choose) for public feedback. Include the
Folio version from Settings → About, operating system, installer type and steps that reproduce the
problem. Use a small synthetic example when possible. Before attaching screenshots or excerpts,
remove usernames, paths, hostnames, credentials, document contents and terminal output that reveals
private information. A crash log is local and may contain details from the error message.

For security reports, follow the [private reporting instructions](../.github/SECURITY.md).

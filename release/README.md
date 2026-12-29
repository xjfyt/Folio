# Building and releasing Folio

Folio is maintained independently in [xjfyt/Folio](https://github.com/xjfyt/Folio). Development, reviews and release candidates use `main`. [GitHub Releases](https://github.com/xjfyt/Folio/releases) provides manual downloads. Windows installers are unsigned. macOS bundles use ad hoc signatures without Apple notarization.

| Workflow | Trigger | Result |
| --- | --- | --- |
| [CI](../.github/workflows/ci.yml) | A pull request, push to `main` or manual run | Read-only checks. Changes to the title bar, rendering or window input select Linux, macOS and Windows tests on ready PRs. |
| [Windows packages](../.github/workflows/windows-packages.yml) | Selected changes on `main`, a manual run or a call from the release workflow | Windows installer and portable artifacts. The standalone job targets x64. |
| [Folio release](../.github/workflows/folio-release.yml) | Manual run, with publishing off by default | Builds and verifies all platforms. Only an explicit publish request for a matching `main` commit enables the job with repository write access. |

## Build without publishing

Install the [platform prerequisites](../.github/CONTRIBUTING.md#build-a-development-copy). Run these commands from the repository root using Bash or Git Bash on Windows.

```sh
bash release/build.sh -p folio -p folio-pty
./target/release/folio --version
```

The [build script](build.sh) remaps compiler paths and removes inherited update channels and signing variables. Keep the editor and terminal helper together. Cargo produces `folio` and `folio-pty`. Installers use `Folio` and `Folio-pty` with an `.exe` suffix on Windows.

- **macOS** — `cargo xtask app` builds a local app. [The packaging script](folio/macos.sh) checks both containers, the executable architecture, minimum OS, signature, resources and absence of update feeds.
- **Linux** — [The native packaging script](folio/linux.sh) uses the pinned [build image](linux/baseline.env). It checks the glibc requirement, extracts each package and verifies the desktop entries, launchers, terminal helper and licenses.
- **Windows** — [Installer checks](windows/verify.ps1) run on disposable runners. The [x64 migration suite](windows/verify-folio-upgrade.ps1) rebuilds installer fixtures from Folio 0.1.0 through 0.1.3. It exercises installation paths, shortcuts and file associations.
- **Browser** — Install `wasm32-unknown-unknown` and the `wasm-bindgen-cli` version printed by `node release/web/bindgen-version.mjs`. Run `bash release/web/build.sh`. The entry point `target/wasm-dist/folio_web.js` exports both `FolioWasm` and the compatible `PlinthWasm` name.

## Prepare a release

1. Set an unused stable `X.Y.Z` in [VERSION](../VERSION). Add a matching `## X.Y.Z · YYYY-MM-DD` section to the [English](../docs/changelog/en.md) and [Chinese](../docs/changelog/zh-CN.md) changelogs. Use the existing category headings and include the changes available in the release build.
2. Run the [local checks](../.github/CONTRIBUTING.md#before-opening-a-pull-request). The workflow tests use Node.js and Ruby’s standard YAML library. For an upgrade, also run `cargo xtask check-data-compat` against a committed candidate. Record the tested baseline and the candidate SHA.
3. Merge to `main`, confirm the exact source commit and review its CI results. For a packaging rehearsal, run **Folio release** with **publish** unchecked. Its read-only jobs generate the following 19 packages and a separate `SHA256SUMS.txt`.

| Platform | Architectures | Formats |
| --- | --- | --- |
| Windows | x64 and arm64 | Per-user setup EXE, all-users MSI and portable ZIP |
| macOS | x64 and arm64 | DMG and ZIP |
| Linux | x64 and arm64 | DEB, RPM, tar.gz and AppImage |
| Browser | WebAssembly | Library ZIP |

## Publish and verify

Run **Folio release** on `main` with **publish** enabled and the complete reviewed commit ID in **expected_sha**. The workflow builds fresh packages. The [publisher](folio/publish.mjs) checks the repository, branch, commit and checksums before creating a new tag and draft. It checks the tag and branch again and verifies every uploaded digest before publishing. A duplicate tag stops the run.

If the branch moves or publication is interrupted, record the workflow run, commit, tag and draft state. Keep existing tags and downloads intact. Never force a branch, push a release tag by hand or replace published packages. Use a fresh version for a corrected publication.

Record the following outcomes separately.

- **Source** — Commit, version, CI link and skipped or blocked checks.
- **Build** — Target architectures, package list and checksum file. Distinguish emulator checks from native runs.
- **Distribution** — Published release URL, matching source link and download checksums. To update the [Scoop manifest](../bucket/folio.json), verify both portable downloads, then run `node release/windows/scoop.mjs --version "$version" --checksums /path/to/SHA256SUMS.txt` and `node release/windows/scoop.mjs --check`. Review the manifest change like any other source change.
- **Upgrade** — On each available device, install the same architecture and package type over the previous release. Reopen the editor and check the version, documents, unsaved drafts, history, settings, terminal and file associations. Record any untested paths. See the [Chinese upgrade guide](../docs/zh-CN/upgrade.md).

## Compatibility and ownership

Retain the shipped identifiers, including `io.github.loosand.plinth`, `iCloud.io.github.loosand.plinth`, the Windows MSI UpgradeCode `613AD7CC-CBDD-5750-8C4F-4BEA3E98D506` and Linux package and desktop IDs. Preserve [LICENSE](../LICENSE) and [NOTICE](../NOTICE) in the source and packages.

Folio releases require no access to Plinth credentials, signed feeds, mirrors or website. The [historical release notes](UPSTREAM.md), [archived workflows](upstream/workflows), [signed responses](common/legacy-stable) and [test fixtures](tests/appcasts) document prior behavior for compatibility checks. Keep those update channels under their original administration.

## Writing performance

Measure the baseline and candidate serially on the same idle machine, power source, display, scale and window size. Use the same sample set and a clean checkout for each build. Keep the original baseline for retries. Record the commits, binary and sample hashes, display refresh rate, JSONL output and separate stress history, including failures.

```sh
# Baseline checkout
cargo xtask bench 20 --record /path/to/reference.jsonl
# Candidate checkout on the same machine
cargo xtask bench 20 --compare /path/to/reference.jsonl --record target/candidate.jsonl --terminal
cargo xtask markdown --latency
```

[Daily writing (P0)](../xtask/src/bench.rs) uses absolute budgets. [Heavy workloads (P1)](../xtask/src/bench/history.rs) must exceed both the relative and absolute thresholds to count as a regression. Document missing baselines. Stress results (P2) track trends. Crashes, timeouts and invalid readings fail the run in every tier.

On macOS, pin a unique physical display with `PLINTH_BENCH_DISPLAY=2560x1440` when needed. For a two-hour session, sample the same process with `python3 xtask/scripts/bench/writing_memory.py "$pid" > target/writing-memory.csv`. Repeat typing, composition, paste, scrolling and search every 20 minutes, then close extra documents and compare idle memory. Verify system IME and frame presentation on the device. The latency test replays input offscreen.

#!/usr/bin/env bash
# Build a manual-download Folio for one macOS architecture. xtask signs the
# helper first and the enclosing app last, using an ad-hoc identity.
set -euo pipefail
cd "$(dirname "$0")/../.."
target="${1:?pass a macOS Rust target}"
case "$target" in
  aarch64-apple-darwin) arch=arm64; label=arm64 ;;
  x86_64-apple-darwin) arch=x86_64; label=x64 ;;
  *) echo "Unsupported macOS target $target" >&2; exit 2 ;;
esac
[[ "$(uname -s)" == Darwin ]] || { echo "Requires macOS" >&2; exit 2; }

unset PLINTH_UPDATE_CHANNELS PLINTH_UPDATE_PUBLIC_KEY PLINTH_UPDATE_PRIVATE_KEY PLINTH_UNIFIED_UPDATE_PRIVATE_KEY
version="$(node release/common/version.mjs)"
stem="Folio-$version-macos-$label"
mkdir -p dist
for ext in dmg zip; do
  [[ ! -e "dist/$stem.$ext" ]] || { echo "Already exists: $stem.$ext" >&2; exit 1; }
done

MACOSX_DEPLOYMENT_TARGET=11.0 bash release/build.sh --target "$target" -p folio -p folio-pty
cargo xtask app --target "$target" --no-build
bundle="$PWD/target/$target/release/bundle"
work="$(mktemp -d "$bundle/.folio.XXXXXX")"
mounted=false
cleanup() {
  if $mounted; then
    hdiutil detach -quiet "$work/mount" || return 1
  fi
  rm -rf "$work"
}
trap cleanup EXIT

app="$bundle/Folio.app"
cargo xtask dmg --app "$app" --output "$work/$stem.dmg"
ditto -c -k --keepParent "$app" "$work/$stem.zip"

# Inspect the actual archives, including the helper's deployment target and
# the sealed resources, without launching an Intel build on an ARM runner.
verify_app() {
  local contents="$1/Contents" binary
  codesign --verify --deep --strict --verbose=2 "$1"
  for binary in Folio Folio-pty; do
    [[ -x "$contents/MacOS/$binary" ]]
    [[ "$(lipo -archs "$contents/MacOS/$binary")" == "$arch" ]]
  done
  [[ -s "$contents/Resources/Folio.icns" ]]
  cmp LICENSE "$contents/Resources/LICENSE"
  cmp NOTICE "$contents/Resources/NOTICE"
  python3 - "$contents" "$version" <<'PY'
import pathlib
import plistlib
import re
import subprocess
import sys

contents = pathlib.Path(sys.argv[1])
for folder in ["MacOS", "Resources"]:
    for item in (contents / folder).iterdir():
        if item.name.lower().startswith("plinth"):
            sys.exit(f"Unexpected legacy filename: {item}")
info = plistlib.loads((contents / "Info.plist").read_bytes())
for key, value in {
    "CFBundleDisplayName": "Folio",
    "CFBundleName": "Folio",
    "CFBundleIdentifier": "io.github.loosand.plinth",
    "CFBundleExecutable": "Folio",
    "CFBundleIconFile": "Folio",
    "CFBundleShortVersionString": sys.argv[2],
    "CFBundleVersion": sys.argv[2],
}.items():
    if info.get(key) != value:
        sys.exit(f"Incorrect {key} in {contents}")
if {"SUFeedURL", "PlinthUpdateFeeds", "PlinthUpdateBetaFeeds"} & info.keys():
    sys.exit("Unexpected update feed in Folio")

def components(version):
    parts = [int(n) for n in version.split(".")]
    return parts + [0] * (3 - len(parts))

for name in ["Folio", "Folio-pty"]:
    build = subprocess.check_output(["vtool", "-show-build", contents / "MacOS" / name], text=True)
    minimum = re.search(r"^\s*(?:minos|version)\s+([\d.]+)", build, re.MULTILINE)
    if not minimum or components(minimum[1]) > components(info["LSMinimumSystemVersion"]):
        sys.exit(f"Incompatible deployment target for {name}: {build}")
PY
}

ditto -x -k "$work/$stem.zip" "$work/unpacked"
verify_app "$work/unpacked/Folio.app"
mkdir "$work/mount"
hdiutil attach -quiet -readonly -nobrowse -noautoopen -mountpoint "$work/mount" "$work/$stem.dmg"
mounted=true
[[ "$(readlink "$work/mount/Applications")" == /Applications ]]
verify_app "$work/mount/Folio.app"
hdiutil detach -quiet "$work/mount"
mounted=false

# Link only verified containers, refusing to overwrite an existing package.
ln "$work/$stem.dmg" "$work/$stem.zip" dist/

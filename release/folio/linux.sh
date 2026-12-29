#!/usr/bin/env bash
# Keep package and desktop IDs stable across upgrades while shipping Folio executables.
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd -P)"
cd "$root"
target="${1:?expected a native Rust target triple}"
# shellcheck source=release/linux/target.sh
source release/linux/target.sh
[[ "$(uname -m)" == "$machine" ]] || { echo "Expected a native $machine runner" >&2; exit 1; }
version="$(node release/common/version.mjs)"
stem="Folio-$version-$platform"
pkg_version="$(printf '%s' "$version" | tr '-' '~')"
release="$root/target/$target/release"
dist="$root/dist"
work="$(mktemp -d)"
trap 'rm -rf -- "$work"' EXIT

if [[ "${GITHUB_ACTIONS:-}" == true ]]; then
  sudo apt-get -o Acquire::Retries=3 update
  sudo apt-get -o Acquire::Retries=3 install -y build-essential pkg-config libxkbcommon-dev \
    libwayland-dev libx11-dev libxi-dev libxcursor-dev libxrandr-dev desktop-file-utils \
    squashfs-tools patchelf rpm rpm2cpio cpio
fi

# Folio uses manual downloads. Use the repository's
# pinned native build image so the glibc requirement in the deb stays accurate.
unset PLINTH_UPDATE_CHANNELS PLINTH_UPDATE_PUBLIC_KEY PLINTH_UPDATE_PRIVATE_KEY PLINTH_UNIFIED_UPDATE_PRIVATE_KEY
node release/linux/download-tools.mjs || { sleep 5; node release/linux/download-tools.mjs; }
bash release/linux/baseline.sh env CARGO_PROFILE_RELEASE_LTO=thin CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 \
  bash release/build.sh --target "$target" -p folio -p folio-pty
bash release/linux/baseline.sh cargo xtask icons "target/$target/release/bundle/icons"
bash release/linux/verify-baseline.sh "$release/folio" "$release/folio-pty"

mkdir -p "$dist" "$work/$stem" "$work/files" "$work/rpm-root"
install -m755 "$release/folio" "$work/$stem/Folio"
install -m755 "$release/folio-pty" "$work/$stem/Folio-pty"
install -m644 LICENSE NOTICE -t "$work/$stem"
tar -C "$work" -czf "$dist/$stem.tar.gz" "$stem"
mkdir "$work/unpacked"
tar -C "$work/unpacked" -xzf "$dist/$stem.tar.gz"
for file in LICENSE NOTICE Folio Folio-pty; do
  cmp "$work/$stem/$file" "$work/unpacked/$stem/$file"
done
test "$("$work/unpacked/$stem/Folio" --version)" = "Folio $version"

# Package using the shared Linux desktop entries, license files, dependencies
# and file manager integration. The shared staging filenames follow the
# upstream signed feed. Only Folio filenames leave this build.
PLINTH_BUILD_DEB=true bash release/linux/package.sh "$target"
install -m644 "$release/bundle/deb/Plinth-$version-$platform.deb" "$dist/$stem.deb"
install -m755 "$release/bundle/appimage/Plinth-$version-$platform.AppImage" "$dist/$stem.AppImage"
test "$(dpkg-deb -f "$dist/$stem.deb" Architecture)" = "$deb_arch"
test "$(dpkg-deb -f "$dist/$stem.deb" Version)" = "$pkg_version"
dpkg-deb -x "$dist/$stem.deb" "$work/deb-root"
(cd "$work" && "$dist/$stem.AppImage" --appimage-extract >/dev/null)
test -d "$work/squashfs-root/usr/lib"
test -z "$(find "$work/squashfs-root/usr/lib" -name 'libwayland*' -print -quit)"
test "$("$work/squashfs-root/AppRun" --version)" = "Folio $version"

# rpmbuild on the native host uses the same spec without a second build VM.
install -m755 "$release/folio" "$release/folio-pty" -t "$work/files"
install -m644 release/linux/*.desktop release/linux/file-manager/* "$release/bundle/icons/folio.png" \
  LICENSE NOTICE -t "$work/files"
rpmbuild -bb --target "$machine" --define "_topdir $work/rpmbuild" \
  --define "plinth_version $pkg_version" --define "plinth_files $work/files" release/linux/rpm/plinth.spec
install -m644 "$work/rpmbuild/RPMS/$machine/plinth-$pkg_version-1.$machine.rpm" "$dist/$stem.rpm"
test "$(rpm -qp --qf '%{ARCH}:%{VERSION}' "$dist/$stem.rpm")" = "$machine:$pkg_version"
(cd "$work/rpm-root" && rpm2cpio "$dist/$stem.rpm" | cpio --quiet -id --no-absolute-filenames)

for tree in deb-root rpm-root squashfs-root; do
  usr="$work/$tree/usr"
  grep -Fxq 'Name=Folio' "$usr/share/applications/plinth.desktop"
  grep -Fxq 'Exec=Folio %F' "$usr/share/applications/plinth.desktop"
  grep -Fxq 'Icon=Folio' "$usr/share/applications/plinth.desktop"
  test -f "$usr/share/icons/hicolor/256x256/apps/Folio.png"
  test -x "$usr/bin/Folio-pty"
  test ! -e "$usr/bin/plinth"
  test ! -e "$usr/bin/plinth-pty"
  test "$("$usr/bin/Folio" --version)" = "Folio $version"
  docs=doc
  if [[ "$tree" == rpm-root ]]; then docs=licenses; fi
  for file in LICENSE NOTICE; do cmp "$file" "$usr/share/$docs/plinth/$file"; done
  if [[ "$tree" != squashfs-root ]]; then
    bash release/linux/verify-file-manager.sh "$work/$tree"
  fi
done

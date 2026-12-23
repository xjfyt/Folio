#!/usr/bin/env bash
# Run against an extracted package tree or an installed package in the release test container.
set -euo pipefail
share=$(cd -P "${1%/}/usr/share" && pwd)
templates="$share/Folio/file-manager"
configure="$templates/configure"
test -x "$configure"
grep -q 'text/markdown;' "$share/applications/plinth.desktop"
grep -qx 'MimeType=x-scheme-handler/plinth;' "$share/applications/plinth-url-handler.desktop"
grep -Fxq 'Exec=Folio %u' "$share/applications/plinth-url-handler.desktop"
for path in "$share/kio/servicemenus"/{plinth,Folio}-open-* "$share/nemo/actions"/{plinth,Folio}-open-*; do
  [[ ! -e "$path" && ! -L "$path" ]]
done
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export XDG_DATA_HOME="$work/local data"
for manager in dolphin nemo; do
  if [[ $manager = dolphin ]]; then
    dir="$XDG_DATA_HOME/kio/servicemenus"
    ext=desktop
  else
    dir="$XDG_DATA_HOME/nemo/actions"
    ext=nemo_action
  fi
  file="$dir/Folio-open-file.$ext"
  folder="$dir/Folio-open-folder.$ext"
  background="$dir/Folio-open-current-folder.$ext"
  legacy="$dir/plinth-open-file.$ext"
  mkdir -p "$dir"
  ln -s "$share/plinth/file-manager/plinth-open-file.$ext" "$legacy"
  "$configure" enable "$manager" files
  [[ ! -L "$file" && -f "$legacy" ]]
  grep -Fxq 'Exec=Folio %F' "$legacy"
  "$configure" disable "$manager" files
  [[ ! -L "$legacy" ]]
  "$configure" enable "$manager" files
  "$configure" enable "$manager" files
  [[ -L "$file" && -f "$file" && ! -e "$folder" && ! -e "$background" ]]
  "$configure" enable "$manager" folders
  [[ -L "$folder" && -f "$folder" ]]
  grep -Fxq 'Exec=Folio %F' "$folder"
  if [[ $manager = nemo ]]; then
    [[ -L "$background" && -f "$background" ]]
    grep -Fxq 'Exec=Folio %P' "$background"
  else
    [[ -x "$file" && -x "$folder" ]]
    if grep -q 'X-KDE-Priority=TopLevel' "$file" "$folder"; then exit 1; fi
  fi
  "$configure" disable "$manager" files
  [[ ! -L "$file" && -L "$folder" ]]
  "$configure" disable "$manager" all
  [[ ! -L "$folder" && ! -L "$background" ]]
  echo custom >"$folder"
  if "$configure" enable "$manager" all 2>/dev/null; then exit 1; fi
  [[ ! -L "$file" ]]
  "$configure" disable "$manager" all
  grep -qx custom "$folder"
done

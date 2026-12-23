#!/bin/sh
# Stage inactive actions only. Existing per-user links point at the old template paths.
set -eu
src=$(dirname "$0")
templates=$1/Folio/file-manager
legacy=$1/plinth/file-manager
install -Dm755 "$src/configure" "$templates/configure"
mkdir -p "$legacy"
for file in "$src"/plinth-open-*.desktop "$src"/plinth-open-*.nemo_action; do
    old=${file##*/}
    name=Folio-${old#plinth-}
    case "$old" in *.desktop) mode=755 ;; *) mode=644 ;; esac
    install -m "$mode" "$file" "$templates/$name"
    ln -s "../../Folio/file-manager/$name" "$legacy/$old"
done

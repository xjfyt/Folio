#!/usr/bin/env bash
# Rust embeds source paths in diagnostics even in stripped binaries. Remap them at
# compile time, before generating bindings, signing or packaging any artifacts.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd -P)"
cd "$root"

# Folio uses manual downloads. A maintainer's shell may still carry signing or feed
# variables from another build. Keep those values out of every packaged binary.
unset PLINTH_UPDATE_CHANNELS PLINTH_UPDATE_PUBLIC_KEY PLINTH_UPDATE_PRIVATE_KEY PLINTH_UNIFIED_UPDATE_PRIVATE_KEY

# Cargo uses ASCII unit separators for arguments containing spaces. Preserve the
# caller's existing flag order and Cargo's precedence over plain RUSTFLAGS.
if [[ -z "${CARGO_ENCODED_RUSTFLAGS+x}" ]]; then
    CARGO_ENCODED_RUSTFLAGS=""
    if [[ -n "${RUSTFLAGS:-}" ]]; then
        read -r -a flags <<< "$RUSTFLAGS"
        CARGO_ENCODED_RUSTFLAGS="$(IFS=$'\x1f'; echo "${flags[*]}")"
    fi
fi
remap_source_dir() {
    local source="$1" label="$2"
    if command -v cygpath >/dev/null; then
        source="$(cygpath -aw "$source")"
    fi
    CARGO_ENCODED_RUSTFLAGS+="${CARGO_ENCODED_RUSTFLAGS:+$'\x1f'}--remap-path-prefix=$source=$label"
}
# rustc applies the last matching prefix.
remap_source_dir "$HOME" /home/build
remap_source_dir "${CARGO_HOME:-$HOME/.cargo}" /cargo
remap_source_dir "${RUSTUP_HOME:-$HOME/.rustup}" /rustup
remap_source_dir "$root" /folio
export CARGO_ENCODED_RUSTFLAGS
exec cargo build --locked --release "$@"

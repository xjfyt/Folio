#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
OUT_NAME="${FOLIO_WASM_OUT_NAME:-folio_web}"
[[ "$OUT_NAME" == plinth_web || "$OUT_NAME" == folio_web ]] || exit 2
OUT_DIR="${FOLIO_WASM_OUT_DIR:-${PLINTH_WASM_OUT_DIR:-$ROOT/target/wasm-dist}}"

usage() {
  cat <<'EOF'
Usage: bash release/web/build.sh [--out-dir <dir> | <dir>]

Build folio-web for wasm32-unknown-unknown and write the JS/TS/WASM bundle to <dir>.
Defaults to $FOLIO_WASM_OUT_DIR, then $PLINTH_WASM_OUT_DIR or target/wasm-dist.
EOF
}

while (( $# > 0 )); do
  case "$1" in
    -h|--help)
      usage
      exit 0
      ;;
    --out-dir)
      if (( $# < 2 )); then
        echo "Missing directory after --out-dir" >&2
        exit 2
      fi
      OUT_DIR="$2"
      shift 2
      ;;
    -*)
      echo "Unknown option: $1" >&2
      usage >&2
      exit 2
      ;;
    *)
      OUT_DIR="$1"
      shift
      ;;
  esac
done

cd "$ROOT"
mkdir -p "$OUT_DIR"

echo "==> Building folio-web (wasm32-unknown-unknown release)..."
bash release/build.sh -p folio-web --target wasm32-unknown-unknown

WASM_IN="${CARGO_TARGET_DIR:-$ROOT/target}/wasm32-unknown-unknown/release/folio_web.wasm"

echo "==> Generating JS/TS bindings via wasm-bindgen..."
wasm-bindgen \
  "$WASM_IN" \
  --out-name "$OUT_NAME" \
  --target web \
  --out-dir "$OUT_DIR"

if [[ "$OUT_NAME" == folio_web ]]; then
  for ext in js d.ts; do
    printf '\nexport { PlinthWasm as FolioWasm };\n' >> "$OUT_DIR/$OUT_NAME.$ext"
  done
fi

WASM_OUT="$OUT_DIR/${OUT_NAME}_bg.wasm"
if command -v wasm-opt >/dev/null 2>&1; then
  echo "==> Optimizing Wasm binary with wasm-opt -Os..."
  wasm-opt -Os --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext "$WASM_OUT" -o "$WASM_OUT"
fi

echo "==> Built Wasm assets in $OUT_DIR:"
ls -lh \
  "$OUT_DIR/${OUT_NAME}.js" \
  "$OUT_DIR/${OUT_NAME}.d.ts" \
  "$OUT_DIR/${OUT_NAME}_bg.wasm" \
  "$OUT_DIR/${OUT_NAME}_bg.wasm.d.ts"
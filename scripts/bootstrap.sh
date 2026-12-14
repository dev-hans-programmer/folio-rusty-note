#!/bin/sh
set -eu
FOLIO_ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
export CARGO_HOME="$FOLIO_ROOT/.tools/cargo"
export RUSTUP_HOME="$FOLIO_ROOT/.tools/rustup"
mkdir -p "$FOLIO_ROOT/work"
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs -o "$FOLIO_ROOT/work/rustup-init.sh"
sh "$FOLIO_ROOT/work/rustup-init.sh" -y --no-modify-path --profile minimal --component rustfmt --component clippy
echo 'Ready. Run ./scripts/run.sh'

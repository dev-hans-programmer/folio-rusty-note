#!/bin/sh
FOLIO_ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
if [ -x "$FOLIO_ROOT/.tools/cargo/bin/cargo" ]; then
  export CARGO_HOME="$FOLIO_ROOT/.tools/cargo"
  export RUSTUP_HOME="$FOLIO_ROOT/.tools/rustup"
  export PATH="$CARGO_HOME/bin:$PATH"
fi

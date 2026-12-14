#!/bin/sh
set -eu
. "$(dirname "$0")/env.sh"
cd "$FOLIO_ROOT"
exec cargo run -- "$@"

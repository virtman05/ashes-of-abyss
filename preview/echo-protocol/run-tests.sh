#!/usr/bin/env bash
set -euo pipefail
here=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
source_path=${1:-"$here/../src/samurai/duel.rs"}
export ASHES_DUEL_SOURCE=$(realpath "$source_path")
: "${RUSTC:=rustc}"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
sha256sum "$ASHES_DUEL_SOURCE"
"$RUSTC" --edition 2021 --test "$here/lib.rs" -o "$tmp/echo-tests"
"$tmp/echo-tests"
python "$here/schema-test.py"

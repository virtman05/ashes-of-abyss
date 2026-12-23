#!/usr/bin/env bash
# Run from any directory. No Cargo, Bevy renderer, browser, network or dependencies.
set -euo pipefail
here=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
out=${1:-$(mktemp -d /tmp/ashes-combat-matrix.XXXXXX)}
seconds=${2:-900}
mkdir -p "$out"
out=$(cd "$out" && pwd)
: "${RUSTC:=rustc}"
"$RUSTC" --version > "$out/rust-version.txt"
sha256sum "$here/../src/samurai/duel.rs" > "$out/duel-sha256.txt"
"$RUSTC" --edition 2021 --cfg balance_cancel --cfg balance_facing --test "$here/combat-matrix.rs" -o "$out/matrix-tests"
"$out/matrix-tests" | tee "$out/tests.log"
"$RUSTC" --edition 2021 --cfg balance_cancel --cfg balance_facing -O "$here/combat-matrix.rs" -o "$out/matrix"
for controller in initial revised; do
  "$out/matrix" "$seconds" "$controller" > "$out/$controller.csv"
  "$out/matrix" "$seconds" "$controller" > "$out/$controller.repeat.csv"
  cmp "$out/$controller.csv" "$out/$controller.repeat.csv"
  test "$(wc -l < "$out/$controller.csv")" -eq 49
done
printf '96 scenarios across two control policies; each replay byte-identical. Results: %s\n' "$out"

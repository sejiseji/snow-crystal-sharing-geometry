#!/bin/sh
set -eu
cd "$(dirname "$0")"
LEAN=${LEAN:-lean}
CARGO=${CARGO:-cargo}
if grep -Eq '(^|[[:space:]])(sorry|admit)([[:space:]]|$)|^[[:space:]]*axiom[[:space:]]' theory/Subgroups.lean; then
  echo "proof placeholder or new axiom" >&2; exit 1
fi
"$LEAN" theory/Subgroups.lean > results/lean.log 2>&1
if grep -Eq 'sorryAx|error:|warning: declaration uses' results/lean.log; then cat results/lean.log; exit 2; fi
"$CARGO" test --quiet > results/rust-debug.log 2>&1
"$CARGO" test --release --quiet > results/rust-release.log 2>&1
TMPFILE=$(mktemp "${TMPDIR:-/tmp}/scsg-subgroups.XXXXXXXX")
trap 'rm -f "$TMPFILE"' EXIT HUP INT TERM
"$CARGO" run --release --quiet --bin replay > "$TMPFILE"
python3 oracle.py "$TMPFILE" > results/oracle.json
if [ "${1:-}" = --benchmark ]; then
  "$CARGO" run --release --quiet --bin bench > results/benchmark.csv
  python3 bench_summary.py results/benchmark.csv > results/benchmark.json
fi
echo "PASS Lean, Rust debug/release, independent integer oracle"

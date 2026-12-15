#!/usr/bin/env bash
# The Rust coverage gate, in one place for CI and for local runs: every function must be
# run by at least one test, and at least 90% of lines.
# The Godot glue only runs inside Godot, so the GDScript tests and the smoke test cover
# it instead: stb-godot's lib.rs, glue.rs and every bridge file named *_api.rs. A new
# bridge is exempt by its name, with nothing to add here; anything with logic in it
# belongs in an engine-free module that this gate does measure.
# Output is a digest, not the per-file table: the files with an untested function, the
# totals and any error. STB_COVERAGE_TABLE=1 prints the whole table as well.
# Usage: scripts/coverage.sh   (needs cargo-llvm-cov: cargo install cargo-llvm-cov)
set -euo pipefail
# shellcheck source=scripts/lib/coverage.sh
. "$(dirname "$0")/lib/coverage.sh"
# Files left out of the measurement, as a regular expression on their paths.
godot_glue='stb-godot/src/(lib|glue|[a-z0-9_]+_api)\.rs'
min_functions=100
min_lines=90

# Keep the tool's whole output in a temporary file that is always cleaned up.
report="$(mktemp "${TMPDIR:-/tmp}/stb-coverage.XXXXXX")"
trap 'rm -f "$report"' EXIT
status=0
cargo llvm-cov --workspace --ignore-filename-regex "$godot_glue" \
  --fail-under-functions "$min_functions" --fail-under-lines "$min_lines" --summary-only \
  >"$report" 2>&1 || status=$?

[ "${STB_COVERAGE_TABLE:-}" != 1 ] || cat "$report"
digest="$(coverage_digest "$report")"
if [ -n "$digest" ]; then
  echo "$digest"
else
  # No table at all means the build or a test failed first: show how the run ended.
  tail -n 40 "$report"
fi
exit "$status"

#!/usr/bin/env bash
# Unit tests for scripts/lib/coverage.sh: one test per function (NFR-10), against a small
# table in cargo-llvm-cov's summary format, so they need no Rust build.
# Usage: scripts/tests/test-coverage.sh   (exits non-zero if any test fails)
set -uo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
work="$(mktemp -d "${TMPDIR:-/tmp}/stb-coverage-test.XXXXXX")"
trap 'rm -rf "$work"' EXIT
# shellcheck source=scripts/lib/coverage.sh
. "$here/../lib/coverage.sh"

failures=0
# Compares two values and reports a failure with the test's name.
assert_eq() {
  if [ "$2" != "$3" ]; then
    echo "FAIL $1: expected '$2', got '$3'"
    failures=$((failures + 1))
  fi
}

test_coverage_digest() {
  # Build noise, the header, a clean file, a file with two untested functions, the totals
  # and the tool's error line, laid out as cargo-llvm-cov prints them.
  cat >"$work/failing.txt" <<'TABLE'
   Compiling stb-core v0.1.0
Filename       Regions  Missed Regions  Cover  Functions  Missed Functions  Executed  Lines  Missed Lines  Cover  Branches  Missed Branches  Cover
---------------------------------------------------------------------------------------------------------
stb-core/src/clean.rs   40   0   100.00%   4   0   100.00%   34   0   100.00%   0   0   -
stb-core/src/kerb.rs    35   9    74.29%   5   2    60.00%   20   7    65.00%   0   0   -
---------------------------------------------------------------------------------------------------------
TOTAL                   75   9    88.00%   9   2    77.78%   54   7    87.04%   0   0   -
error: functions coverage rate is 77.78%, lower than the threshold 100%
TABLE
  assert_eq "digest failing" "$(printf '%s\n' \
    'stb-core/src/kerb.rs: 2 untested function(s), 7 missed lines' \
    'TOTAL: 2 untested function(s), 7 missed lines, line coverage 87.04%' \
    'error: functions coverage rate is 77.78%, lower than the threshold 100%')" \
    "$(coverage_digest "$work/failing.txt")"
  # A passing run is one line: the totals.
  grep -v 'kerb.rs\|^error' "$work/failing.txt" | sed 's/^TOTAL .*/TOTAL 40 0 100.00% 4 0 100.00% 34 0 100.00% 0 0 -/' >"$work/passing.txt"
  assert_eq "digest passing" "TOTAL: 0 untested function(s), 0 missed lines, line coverage 100.00%" "$(coverage_digest "$work/passing.txt")"
  # Output with no table (a build that failed first) gives nothing, so the caller shows the log's end.
  printf '   Compiling stb-core\nwarning: unused variable\n' >"$work/none.txt"
  assert_eq "digest no table" "" "$(coverage_digest "$work/none.txt")"
}

# Every helper in the library must have a test_<name> here (the scripts' version of
# the 100% function coverage gate the Rust and GDScript code have).
for fn in $(bash -c ". '$here/../lib/coverage.sh' && declare -F" | awk '{ print $3 }'); do
  if ! declare -F "test_$fn" >/dev/null; then
    echo "FAIL coverage: $fn has no test_$fn"
    failures=$((failures + 1))
  fi
done

# Run every test_* function defined above, so a new test cannot be forgotten.
for t in $(declare -F | awk '$3 ~ /^test_/ { print $3 }'); do
  "$t"
done
if [ "$failures" -gt 0 ]; then
  echo "$failures coverage helper check(s) failed"
  exit 1
fi
echo "coverage helper tests passed"

#!/usr/bin/env bash
# Unit tests for scripts/lib/edit-timing.sh: one test per function (NFR-10).
# Usage: scripts/tests/test-edit-timing.sh   (exits non-zero if any test fails)
set -uo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
work="$(mktemp -d "${TMPDIR:-/tmp}/stb-edit-timing-test.XXXXXX")"
trap 'rm -rf "$work"' EXIT
# shellcheck source=scripts/lib/edit-timing.sh
. "$here/../lib/edit-timing.sh"

failures=0
# Compares two values and reports a failure with the test's name.
assert_eq() {
  if [ "$2" != "$3" ]; then
    echo "FAIL $1: expected '$2', got '$3'"
    failures=$((failures + 1))
  fi
}

line="EDIT_TIMING map_select_ms=22.1 map_edit_ms=21.0 preview_edit_ms=116"

test_timing_line() {
  printf 'Godot Engine v4.7.2\nnot EDIT_TIMING here\n%s\nEDIT_TIMING second=1\n' "$line" >"$work/run.log"
  assert_eq "first report line" "$line" "$(timing_line "$work/run.log")"
  printf 'Godot Engine v4.7.2\n' >"$work/none.log"
  timing_line "$work/none.log" >/dev/null
  assert_eq "no line fails" 1 $?
}

test_timing_ms() {
  assert_eq "a fraction rounds up" 23 "$(timing_ms "$line" map_select_ms)"
  assert_eq "a zero fraction still rounds up" 22 "$(timing_ms "$line" map_edit_ms)"
  assert_eq "a whole number is kept" 116 "$(timing_ms "$line" preview_edit_ms)"
  timing_ms "$line" missing_ms >/dev/null
  assert_eq "a missing key fails" 1 $?
  timing_ms "EDIT_TIMING map_edit_ms=fast" map_edit_ms >/dev/null
  assert_eq "a value that is not a number fails" 1 $?
  timing_ms "EDIT_TIMING map_edit_ms=" map_edit_ms >/dev/null
  assert_eq "an empty value fails" 1 $?
}

test_timing_verdict() {
  assert_eq "under the budget" ok "$(timing_verdict 30 50 150)"
  assert_eq "on the budget" ok "$(timing_verdict 50 50 150)"
  assert_eq "over the budget" warn "$(timing_verdict 51 50 150)"
  assert_eq "on the limit" warn "$(timing_verdict 150 50 150)"
  assert_eq "over the limit" fail "$(timing_verdict 151 50 150)"
}

test_timing_line
test_timing_ms
test_timing_verdict
if [ "$failures" -gt 0 ]; then
  echo "$failures edit timing test(s) failed"
  exit 1
fi
echo "edit timing tests passed"

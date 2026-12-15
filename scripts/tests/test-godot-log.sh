#!/usr/bin/env bash
# Unit tests for scripts/lib/godot-log.sh: one test per function (NFR-10).
# Usage: scripts/tests/test-godot-log.sh   (exits non-zero if any test fails)
set -uo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
work="$(mktemp -d "${TMPDIR:-/tmp}/stb-godot-log-test.XXXXXX")"
trap 'rm -rf "$work"' EXIT
# shellcheck source=scripts/lib/godot-log.sh
. "$here/../lib/godot-log.sh"
# The other tests run with an empty allowlist so the real one cannot change their results.
export GODOT_ALLOWED_FILE="$work/empty.txt"
: >"$work/empty.txt"

failures=0
# Compares two values and reports a failure with the test's name.
assert_eq() {
  if [ "$2" != "$3" ]; then
    echo "FAIL $1: expected '$2', got '$3'"
    failures=$((failures + 1))
  fi
}

# A log that looks clean, and one holding each kind of error line.
printf 'Godot Engine v4.7.2\nSMOKE OK\n' >"$work/clean.log"
printf 'SMOKE OK\nSCRIPT ERROR: Invalid access to property\n   at: _preview_3d\n' >"$work/script.log"
printf 'x\nERROR: Condition failed\n' >"$work/engine.log"
printf 'WARNING: Window spawned at invalid position: (0, 0).\n' >"$work/window.log"
printf 'SCRIPT ERROR: Parse Error: Nonexistent function\n' >"$work/parse.log"

test_godot_error_lines() {
  assert_eq "clean log" "" "$(godot_error_lines "$work/clean.log")"
  assert_eq "script error" "SCRIPT ERROR: Invalid access to property" "$(godot_error_lines "$work/script.log")"
  assert_eq "engine error" "ERROR: Condition failed" "$(godot_error_lines "$work/engine.log")"
  assert_eq "window warning" "1" "$(godot_error_lines "$work/window.log" | wc -l | tr -d ' ')"
  assert_eq "ERROR mid-line is not an engine error" "" "$(printf 'no ERROR: here\n' >"$work/mid.log"; godot_error_lines "$work/mid.log")"
}

test_allowlist() {
  printf '# comment\n\nERROR: Condition failed\n' >"$work/allowed.txt"
  assert_eq "allowed line is dropped" "" "$(GODOT_ALLOWED_FILE="$work/allowed.txt" godot_error_lines "$work/engine.log")"
  assert_eq "unlisted line is kept" "1" "$(GODOT_ALLOWED_FILE="$work/allowed.txt" godot_error_lines "$work/script.log" | wc -l | tr -d ' ')"
  assert_eq "missing file allows nothing" "1" "$(GODOT_ALLOWED_FILE="$work/none.txt" godot_error_lines "$work/engine.log" | wc -l | tr -d ' ')"
}

test_godot_judge() {
  godot_judge "$work/clean.log" 0 2>/dev/null
  assert_eq "clean passes" 0 $?
  godot_judge "$work/script.log" 0 2>/dev/null
  assert_eq "script error fails despite exit 0" 1 $?
  godot_judge "$work/window.log" 0 2>/dev/null
  assert_eq "window warning fails" 1 $?
  godot_judge "$work/clean.log" 3 2>/dev/null
  assert_eq "bad exit status fails" 1 $?
}

# A stand-in for Godot that prints what it is told to and exits with a status.
make_fake_godot() {
  # The single quotes are deliberate: $1 and $2 belong to the generated script.
  # shellcheck disable=SC2016
  printf '#!/usr/bin/env bash\nprintf "%%b" "$1"\nexit "$2"\n' >"$work/fake"
  chmod +x "$work/fake"
}

test_godot_run_checked() {
  make_fake_godot
  godot_run_checked "$work/run.log" "$work/fake" 'SMOKE OK\n' 0 >/dev/null 2>&1
  assert_eq "clean run passes" 0 $?
  # The deliberately broken case the runners must catch: success text plus a script error.
  godot_run_checked "$work/run.log" "$work/fake" 'SCRIPT ERROR: boom\nSMOKE OK\n' 0 >/dev/null 2>&1
  assert_eq "SMOKE OK with a script error fails" 1 $?
  godot_run_checked "$work/run.log" "$work/fake" 'SMOKE OK\n' 1 >/dev/null 2>&1
  assert_eq "non-zero exit fails" 1 $?
  assert_eq "output is logged" "SMOKE OK" "$(cat "$work/run.log")"
}

test_godot_error_lines
test_allowlist
test_godot_judge
test_godot_run_checked
if [ "$failures" -ne 0 ]; then
  echo "$failures check(s) failed"
  exit 1
fi
echo "godot-log: all tests passed"

#!/usr/bin/env bash
# Unit tests for scripts/lib/gates.sh: one test per function (NFR-10), plus a check that
# every gate command still appears in the CI workflows, so the local gates cannot drift
# from what CI runs. No test here runs cargo: gates are run with stand-in commands.
# Usage: scripts/tests/test-gates.sh   (exits non-zero if any test fails)
set -uo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
work="$(mktemp -d "${TMPDIR:-/tmp}/stb-gates-test.XXXXXX")"
trap 'rm -rf "$work"' EXIT
# shellcheck source=scripts/lib/gates.sh
. "$here/../lib/gates.sh"
workflows="$here/../../.github/workflows"

failures=0
# Compares two values and reports a failure with the test's name.
assert_eq() {
  if [ "$2" != "$3" ]; then
    echo "FAIL $1: expected '$2', got '$3'"
    failures=$((failures + 1))
  fi
}
# Reports a failure if the command that just ran succeeded when it should not have.
assert_fails() {
  if [ "$2" -eq 0 ]; then
    echo "FAIL $1: expected a failure"
    failures=$((failures + 1))
  fi
}
# Reports a failure unless text $2 contains $3.
assert_has() {
  case "$2" in
    *"$3"*) ;;
    *)
      echo "FAIL $1: '$3' not in '$2'"
      failures=$((failures + 1))
      ;;
  esac
}

test_gate_names() {
  assert_eq "gate_names fast" "fmt clippy file-size scripts test" "$(gate_names fast)"
  assert_has "gate_names full has coverage" "$(gate_names full)" coverage
  gate_names nonsense 2>/dev/null
  assert_fails "gate_names unknown" $?
}

test_gate_command() {
  local gate part
  assert_eq "gate_command fmt" "cargo fmt --all --check" "$(gate_command fmt)"
  assert_has "gate_command work folder" "$(gate_command exports /scratch)" "/scratch/exports/oval_right"
  gate_command nonsense 2>/dev/null
  assert_fails "gate_command unknown" $?
  # Drift guard: each "&&"-separated step of each gate must appear in a CI workflow,
  # apart from the local scratch paths and the Godot binary lookup.
  for gate in $GATES_FULL $GATES_EXTRA; do
    while IFS= read -r part; do
      # shellcheck disable=SC2016 # A literal "$bin" is what the gate text contains.
      part=$(echo "$part" | sed -E 's/^ +//; s/ +$//; s# ?(")?(WORK|\$bin).*$##')
      case "$part" in "bin="* | "mkdir "* | "cd "*) continue ;; esac
      if ! grep -rqF -- "$part" "$workflows"; then
        echo "FAIL drift: gate '$gate' runs '$part', which no CI workflow runs"
        failures=$((failures + 1))
      fi
    done < <(gate_command "$gate" WORK | sed 's/ && /\n/g')
  done
}

test_parse_gates() {
  assert_eq "parse_gates commas" "$(printf 'fmt\ntest')" "$(parse_gates fmt,test)"
  assert_eq "parse_gates spaces" "$(printf 'godot\nweb')" "$(parse_gates "godot web")"
  parse_gates fmt,nonsense >/dev/null 2>&1
  assert_fails "parse_gates unknown" $?
}

test_run_gate() {
  local out
  out=$(run_gate demo "$work" "echo hello")
  assert_eq "run_gate pass status" 0 $?
  assert_has "run_gate pass line" "$out" "PASS demo ("
  assert_eq "run_gate keeps the log" hello "$(cat "$work/demo.log")"
  # A failure reports the log file and shows the end of the output, indented.
  out=$(GATE_TAIL_LINES=1 run_gate demo "$work" "echo first; echo last; exit 3")
  assert_eq "run_gate fail status" 3 $?
  assert_has "run_gate fail line" "$out" "FAIL demo ("
  assert_has "run_gate fail tail" "$out" "    last"
  assert_eq "run_gate tail is cut" "" "$(echo "$out" | grep first)"
  # A failing step in the middle of a pipeline fails the gate.
  run_gate demo "$work" "false | true" >/dev/null
  assert_fails "run_gate pipefail" $?
  run_gate nonsense "$work" >/dev/null 2>&1
  assert_fails "run_gate unknown gate" $?
}

test_run_gates() {
  local out
  # Run in a child shell where the gate table is replaced by stand-ins: fmt passes and
  # every other gate fails, without running any real tool.
  # shellcheck disable=SC2016 # The child shell expands these, not this one.
  local stand_in='gate_command() { case "$1" in fmt) echo true ;; *) echo false ;; esac; }'
  out=$(STB_CHECK_WORK="$work" bash -c ". '$here/../lib/gates.sh'; $stand_in; run_gates fmt")
  assert_eq "run_gates pass status" 0 $?
  assert_has "run_gates pass summary" "$out" "ALL PASSED: fmt"
  out=$(STB_CHECK_WORK="$work" bash -c ". '$here/../lib/gates.sh'; $stand_in; run_gates clippy fmt test")
  assert_fails "run_gates fail status" $?
  assert_has "run_gates lists failures" "$out" "FAILED: clippy test"
  # The gate after a failure still ran.
  assert_has "run_gates keeps going" "$out" "PASS fmt"
}

# Every helper in the library must have a test_<name> here (the scripts' version of
# the 100% function coverage gate the Rust and GDScript code have).
for fn in $(bash -c ". '$here/../lib/gates.sh' && declare -F" | awk '{ print $3 }'); do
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
  echo "$failures gate helper check(s) failed"
  exit 1
fi
echo "gate helper tests passed"

#!/usr/bin/env bash
# Unit tests for scripts/lib/slice.sh: one test per function (NFR-10), against a small
# handoff folder written here, plus a check that the real feature list is usable.
# Usage: scripts/tests/test-slice.sh   (exits non-zero if any test fails)
set -uo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
work="$(mktemp -d "${TMPDIR:-/tmp}/stb-slice-test.XXXXXX")"
trap 'rm -rf "$work"' EXIT
real_log="$here/../../claude_log/archive"

# A handoff in miniature: two features and the note form.
mkdir -p "$work/slices"
printf '# A comment\n\nPit lane\nKerbs\n' >"$work/features.txt"
cp "$real_log/slices/TEMPLATE.md" "$work/slices/TEMPLATE.md"
export SLICE_LOG_DIR="$work"
# shellcheck source=scripts/lib/slice.sh
. "$here/../lib/slice.sh"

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

test_slice_features() {
  assert_eq "features skip comments" "$(printf 'Pit lane\nKerbs')" "$(slice_features)"
  # The real list: no duplicates, and every name is short enough to leave room for an outcome.
  local real
  real=$(SLICE_FEATURES_FILE="$real_log/features.txt" slice_features)
  assert_eq "real features unique" "" "$(echo "$real" | sort | uniq -d)"
  assert_eq "real features short" "" "$(echo "$real" | awk 'length($0) > 30')"
}

test_slice_feature() {
  assert_eq "feature part" "Pit lane" "$(slice_feature "Pit lane: reverse direction")"
  # Only the first separator splits, so an outcome may contain a colon.
  assert_eq "feature first colon" "Kerbs" "$(slice_feature "Kerbs: profiles: flat and rounded")"
  slice_feature "no separator here" >/dev/null
  assert_fails "feature missing separator" $?
}

test_slice_check() {
  slice_check "Pit lane: reverse direction"
  assert_eq "check good name" 0 $?
  slice_check "Slice I" 2>/dev/null
  assert_fails "check bare letter" $?
  slice_check "Gearbox: add ratios" 2>/dev/null
  assert_fails "check unknown feature" $?
  slice_check "pit lane: reverse direction" 2>/dev/null
  assert_fails "check feature spelled differently" $?
  slice_check "Kerbs:  " 2>/dev/null
  assert_fails "check empty outcome" $?
  slice_check "Kerbs: $(printf 'x%.0s' $(seq 1 60))" 2>/dev/null
  assert_fails "check too long" $?
}

test_slice_slug() {
  assert_eq "slug" pit-lane-reverse-direction "$(slice_slug "Pit lane: reverse direction")"
  assert_eq "slug punctuation" start-grid-and-pit-boxes-single-slots "$(slice_slug "Start, grid and pit boxes: single slots!")"
}

test_slice_note_path() {
  assert_eq "note path" "$work/slices/kerbs-profiles.md" "$(slice_note_path "Kerbs: profiles")"
}

test_slice_new_note() {
  local note
  note=$(slice_new_note "Kerbs: profiles" "a kerb can be flat or rounded." "T-200, T-201")
  assert_eq "new note path" "$work/slices/kerbs-profiles.md" "$note"
  assert_eq "new note title" "# Kerbs: profiles (T-200, T-201)" "$(head -n 1 "$note")"
  assert_eq "new note done when" "**Done when:** a kerb can be flat or rounded." "$(grep '^\*\*Done when' "$note")"
  # The rest of the form is kept for the slice to fill in.
  assert_eq "new note keeps form" 1 "$(grep -c '^## What exists now' "$note")"
  # With no tickets the title has no brackets.
  note=$(slice_new_note "Pit lane: markings" "markings can be set.")
  assert_eq "new note no tickets" "# Pit lane: markings" "$(head -n 1 "$note")"
  # An existing note is never overwritten, and a bad name creates nothing.
  slice_new_note "Kerbs: profiles" "again" 2>/dev/null
  assert_fails "new note exists" $?
  slice_new_note "Slice Q" "nothing" 2>/dev/null
  assert_fails "new note bad name" $?
  assert_eq "new note count" 2 "$(find "$work/slices" -name '*.md' -not -name TEMPLATE.md | wc -l | tr -d ' ')"
}

test_slice_decisions_path() {
  assert_eq "decisions path" "$work/decisions/pit-lane-reverse-direction.md" "$(slice_decisions_path "Pit lane: reverse direction")"
}

test_slice_decision() {
  local file
  # The first decision creates the file under the slice's name; later ones append.
  file=$(SLICE_TODAY=2026-12-18 slice_decision "Kerbs: decided" "Red first.** Why: it reads.")
  assert_eq "decision path" "$work/decisions/kerbs-decided.md" "$file"
  SLICE_TODAY=2026-12-19 slice_decision "Kerbs: decided" "White next.**" >/dev/null
  assert_eq "decision file" "$(printf '# Kerbs: decided\n\n- **2026-12-18: Red first.** Why: it reads.\n- **2026-12-19: White next.**')" "$(cat "$file")"
  # A bad name or an empty text writes nothing.
  slice_decision "Slice Q" "text" 2>/dev/null
  assert_fails "decision bad name" $?
  slice_decision "Kerbs: empty" " " 2>/dev/null
  assert_fails "decision empty" $?
  assert_eq "decision files" 1 "$(find "$work/decisions" -name '*.md' | wc -l | tr -d ' ')"
}

# Every helper in the library must have a test_<name> here (the scripts' version of
# the 100% function coverage gate the Rust and GDScript code have).
for fn in $(bash -c ". '$here/../lib/slice.sh' && declare -F" | awk '{ print $3 }'); do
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
  echo "$failures slice helper check(s) failed"
  exit 1
fi
echo "slice helper tests passed"

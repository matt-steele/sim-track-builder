#!/usr/bin/env bash
# Unit tests for scripts/lib/canary.sh: one test per function (NFR-10). Runs offline.
# Usage: scripts/tests/test-canary-lib.sh   (exits non-zero if any test fails)
set -uo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
work="$(mktemp -d "${TMPDIR:-/tmp}/stb-canary-test.XXXXXX")"
trap 'rm -rf "$work"' EXIT
# shellcheck source=scripts/lib/canary.sh
. "$here/../lib/canary.sh"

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

test_canary_minor() {
  assert_eq "canary_minor beta" 4.9 "$(canary_minor 4.9-beta2)"
  assert_eq "canary_minor stable" 4.8 "$(canary_minor 4.8-stable)"
  assert_eq "canary_minor patch" 4.7 "$(canary_minor 4.7.2-stable)"
  canary_minor nightly 2>/dev/null
  assert_fails "canary_minor junk" $?
}

test_canary_check_tag() {
  canary_check_tag 4.9-beta1
  assert_eq "canary_check_tag beta" 0 $?
  canary_check_tag 4.9-rc2
  assert_eq "canary_check_tag rc" 0 $?
  canary_check_tag 4.8-stable 2>/dev/null
  assert_fails "canary_check_tag stable" $?
  canary_check_tag "4.9-beta1/../x" 2>/dev/null
  assert_fails "canary_check_tag junk" $?
}

test_canary_pick() {
  # Newest first, as the releases API lists them.
  assert_eq "canary_pick newer beta" 4.9-rc1 "$(canary_pick 4.8-stable 4.9-rc1 4.9-beta2 4.8-stable)"
  assert_eq "canary_pick skips stable and old" "" "$(canary_pick 4.8-stable 4.8-rc2 4.8-stable 4.7-stable)"
  assert_eq "canary_pick skips a newer stable" "" "$(canary_pick 4.8-stable 4.9-stable)"
  assert_eq "canary_pick dev" 4.10-dev1 "$(canary_pick 4.9-stable 4.10-dev1)"
  assert_eq "canary_pick none" "" "$(canary_pick 4.8-stable)"
  canary_pick junk 4.9-beta1 2>/dev/null
  assert_fails "canary_pick bad pinned tag" $?
}

test_canary_name() {
  assert_eq "canary_name zip" Godot_v4.9-beta1_linux.x86_64.zip \
    "$(canary_name Godot_v4.8-stable_linux.x86_64.zip 4.8-stable 4.9-beta1)"
  assert_eq "canary_name folder" Godot.app/Contents/MacOS/Godot \
    "$(canary_name Godot.app/Contents/MacOS/Godot 4.8-stable 4.9-beta1)"
}

test_canary_sum() {
  printf 'aaa  one.zip\nbbb  two.zip\n' >"$work/sums"
  assert_eq "canary_sum found" bbb "$(canary_sum "$work/sums" two.zip)"
  canary_sum "$work/sums" three.zip 2>/dev/null
  assert_fails "canary_sum missing" $?
}

# Every helper in the library must have a test_<name> here.
for fn in $(bash -c ". '$here/../lib/canary.sh' && declare -F" | awk '{ print $3 }'); do
  if ! declare -F "test_$fn" >/dev/null; then
    echo "FAIL coverage: $fn has no test_$fn"
    failures=$((failures + 1))
  fi
done

for t in $(declare -F | awk '$3 ~ /^test_/ { print $3 }'); do
  "$t"
done
if [ "$failures" -gt 0 ]; then
  echo "$failures canary helper check(s) failed"
  exit 1
fi
echo "canary helper tests passed"

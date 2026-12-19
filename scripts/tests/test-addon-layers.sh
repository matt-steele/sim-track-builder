#!/usr/bin/env bash
# Unit tests for scripts/lib/addon-layers.sh: one test per function (NFR-10).
# Usage: scripts/tests/test-addon-layers.sh   (exits non-zero if any test fails)
set -uo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
work="$(mktemp -d "${TMPDIR:-/tmp}/stb-addon-layers-test.XXXXXX")"
trap 'rm -rf "$work"' EXIT
# shellcheck source=scripts/lib/addon-layers.sh
. "$here/../lib/addon-layers.sh"

failures=0
# Compares two values and reports a failure with the test's name.
assert_eq() {
  if [ "$2" != "$3" ]; then
    echo "FAIL $1: expected '$2', got '$3'"
    failures=$((failures + 1))
  fi
}

test_forbidden_layers() {
  assert_eq "loader" "adapter features" "$(forbidden_layers loader | tr '\n' ' ' | sed 's/ $//')"
  assert_eq "adapter" "loader features" "$(forbidden_layers adapter | tr '\n' ' ' | sed 's/ $//')"
  assert_eq "features" "" "$(forbidden_layers features)"
}

test_layer_of() {
  assert_eq "nested" loader "$(layer_of /a/addon /a/addon/loader/x.gd)"
  assert_eq "top level" "" "$(layer_of /a/addon /a/addon/entry.gd)"
}

test_layer_violations() {
  mkdir -p "$work/ok/loader" "$work/ok/features" "$work/bad/loader" "$work/bad/adapter"
  echo "preload(\"$ADDON_RES/loader/a.gd\")" >"$work/ok/features/f.gd"
  echo "preload(\"$ADDON_RES/loader/b.gd\")" >"$work/ok/loader/b.gd"
  echo "preload(\"$ADDON_RES/features/f.gd\")" >"$work/bad/loader/l.gd"
  echo "preload(\"$ADDON_RES/loader/b.gd\")" >"$work/bad/adapter/a.gd"
  assert_eq "clean add-on" "" "$(layer_violations "$work/ok")"
  assert_eq "two violations" "2" "$(layer_violations "$work/bad" | wc -l | tr -d ' ')"
  assert_eq "names the file" "$work/bad/loader/l.gd: loader must not use features" "$(layer_violations "$work/bad" | grep loader/l.gd)"
}

test_forbidden_layers
test_layer_of
test_layer_violations
if [ "$failures" -ne 0 ]; then
  echo "$failures addon layer test(s) failed"
  exit 1
fi
echo "addon layer tests passed"

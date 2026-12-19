#!/usr/bin/env bash
# Unit tests for scripts/lib/viewer.sh: one test per function (NFR-10).
# Usage: scripts/tests/test-viewer.sh   (exits non-zero if any test fails)
set -uo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
work="$(mktemp -d "${TMPDIR:-/tmp}/stb-viewer-test.XXXXXX")"
trap 'rm -rf "$work"' EXIT
# shellcheck source=scripts/lib/viewer.sh
. "$here/../lib/viewer.sh"

failures=0
# Compares two values and reports a failure with the test's name.
assert_eq() {
  if [ "$2" != "$3" ]; then
    echo "FAIL $1: expected '$2', got '$3'"
    failures=$((failures + 1))
  fi
}

test_link_viewer_addons() {
  # Every add-on is linked and a second run replaces the links without error.
  mkdir -p "$work/godot/addons/stbg_runtime" "$work/godot/addons/stbg_viewer"
  touch "$work/godot/addons/stbg_viewer/marker"
  link_viewer_addons "$work/viewer" "$work/godot"
  link_viewer_addons "$work/viewer" "$work/godot"
  assert_eq "linked" "yes" "$([ -e "$work/viewer/addons/stbg_viewer/marker" ] && echo yes || echo no)"
  # A missing add-on fails and says which.
  rm -rf "$work/godot/addons/stbg_viewer"
  assert_eq "missing fails" "1" "$(link_viewer_addons "$work/viewer" "$work/godot" 2>/dev/null; echo $?)"
}

test_link_viewer_addons
[ "$failures" -eq 0 ] && echo "viewer tests ok"
exit "$failures"

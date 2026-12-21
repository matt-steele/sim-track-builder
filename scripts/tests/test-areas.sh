#!/usr/bin/env bash
# Unit tests for scripts/lib/areas.sh: one test per function (NFR-10). changed_paths runs
# against a throwaway repository, so the tests do not depend on this checkout's state.
# Usage: scripts/tests/test-areas.sh   (exits non-zero if any test fails)
set -uo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
work="$(mktemp -d "${TMPDIR:-/tmp}/stb-areas-test.XXXXXX")"
trap 'rm -rf "$work"' EXIT
# shellcheck source=scripts/lib/areas.sh
. "$here/../lib/areas.sh"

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

test_areas_for_paths() {
  assert_eq "areas core only" "" "$(printf 'crates/stb-core/src/kerb.rs\nclaude_log/archive/DECISIONS.md\nscripts/pr-stack.sh\n' | areas_for_paths)"
  assert_eq "areas godot project" godot "$(echo godot/ui/main.gd | areas_for_paths)"
  assert_eq "areas godot bridge" godot "$(echo crates/stb-godot/src/kerb_api.rs | areas_for_paths)"
  assert_eq "areas godot runner" godot "$(echo scripts/run-godot-tests.sh | areas_for_paths)"
  assert_eq "areas web source" web "$(echo src/core/geometry/arc.ts | areas_for_paths)"
  assert_eq "areas web config" web "$(echo package-lock.json | areas_for_paths)"
  # The web tests write these fixtures, so a change to them must run the web tests.
  assert_eq "areas shared fixtures" web "$(echo crates/stb-core/tests/fixtures/line-reference.json | areas_for_paths)"
  assert_eq "areas blender folder" blender "$(echo blender_plus/src/stb_plus/cli.py | areas_for_paths)"
  assert_eq "areas blender workflow" blender "$(echo .github/workflows/blender-plus.yml | areas_for_paths)"
  assert_eq "areas blender schema" blender "$(echo docs/schema/stb-intermediate/0.1.5/schema.json | areas_for_paths)"
  assert_eq "areas blender action" blender "$(echo .github/actions/build-cholla/action.yml | areas_for_paths)"
  assert_eq "areas both" "$(printf 'godot\nweb')" "$(printf 'src/a.ts\ngodot/b.gd\n' | areas_for_paths)"
  # Names that only look like an area's paths do not count.
  assert_eq "areas near misses" "" "$(printf 'crates/stb-core/src/godot/x.rs\ndocs/src/notes.md\n' | areas_for_paths)"
  assert_eq "areas nothing" "" "$(printf '' | areas_for_paths)"
}

test_rust_needed() {
  assert_eq "rust code" true "$(echo crates/stb-core/src/kerb.rs | rust_needed)"
  assert_eq "rust log notes only" false "$(printf 'claude_log/archive/DECISIONS.md\nclaude_log/archive/slices/kerbs.md\n' | rust_needed)"
  assert_eq "rust top-level docs" false "$(printf 'CLAUDE.md\nREADME.md\n' | rust_needed)"
  assert_eq "rust track polish only" false "$(printf 'blender_plus/src/a.py\n.github/workflows/blender-plus.yml\n' | rust_needed)"
  # A script test reads the slice note form, and features.txt is not a note.
  assert_eq "rust note form" true "$(echo claude_log/archive/slices/TEMPLATE.md | rust_needed)"
  assert_eq "rust embedded presets" true "$(echo blender_plus/presets/presets.json | rust_needed)"
  assert_eq "rust other blender file" false "$(echo blender_plus/src/stb_plus/cli.py | rust_needed)"
  assert_eq "rust feature list" true "$(echo claude_log/archive/features.txt | rust_needed)"
  # A markdown file inside the code still counts, as does one code file among notes.
  assert_eq "rust crate readme" true "$(echo crates/README.md | rust_needed)"
  assert_eq "rust mixed" true "$(printf 'claude_log/archive/DECISIONS.md\nscripts/pr-stack.sh\n' | rust_needed)"
}

test_changed_paths() {
  local repo="$work/repo"
  git init --quiet -b main "$repo"
  (
    cd "$repo" || exit 1
    git config user.email test@example.com
    git config user.name Test
    echo base >base.txt && git add . && git commit --quiet -m base
    git checkout --quiet -b feature
    # One committed change, one uncommitted edit and one new untracked file.
    echo one >committed.txt && git add . && git commit --quiet -m one
    echo edit >>base.txt
    echo new >untracked.txt
    changed_paths main
  ) >"$work/changed.txt" 2>/dev/null
  assert_eq "changed_paths" "$(printf 'base.txt\ncommitted.txt\nuntracked.txt')" "$(cat "$work/changed.txt")"
  (cd "$repo" && changed_paths no-such-ref 2>/dev/null)
  assert_fails "changed_paths unknown base" $?
}

# Every helper in the library must have a test_<name> here (the scripts' version of
# the 100% function coverage gate the Rust and GDScript code have).
for fn in $(bash -c ". '$here/../lib/areas.sh' && declare -F" | awk '{ print $3 }'); do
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
  echo "$failures area helper check(s) failed"
  exit 1
fi
echo "area helper tests passed"

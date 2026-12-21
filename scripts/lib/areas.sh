#!/usr/bin/env bash
# Works out which parts of the project a change touches, so the costly checks for a part
# run only when it changed. One table serves both sides: CI uses it to skip the legacy
# web app's jobs, and scripts/check-all.sh uses it to add the Godot and web gates without
# being asked. Sourced by scripts/changed-areas.sh, scripts/check-all.sh and
# scripts/tests/test-areas.sh.

# Paths (extended regular expressions on repository-relative paths) that belong to the
# legacy web app, including the fixtures its tests share with the Rust core and its workflow.
AREA_WEB='^(src/|e2e/|public/|tools/|presets/|index\.html$|package(-lock)?\.json$|tsconfig|vite\.config|vitest\.config|playwright\.config|\.oxlintrc|\.nvmrc$|scripts/check-size\.mjs$|crates/stb-core/tests/fixtures/|\.github/workflows/ci\.yml$)'
# Paths that the Godot app's smoke and unit tests cover: the project, the bridge crate
# and the scripts that build, fetch and run Godot.
AREA_GODOT='^(godot/|crates/stb-godot/|scripts/godot/|scripts/lib/godot-log\.sh$|scripts/(build-godot|fetch-godot|run-godot-tests)\.sh$)'
# Paths that belong to Track Polish, the Blender stage merged in as blender_plus/: the folder,
# its workflow, the composite action the workflow uses and the schema its pin points at.
AREA_BLENDER='^(blender_plus/|docs/schema/|\.github/workflows/blender-plus\.yml$|\.github/actions/build-cholla/)'
# Every area name, in the order they are printed.
AREAS="godot web blender"
# Paths that no job of the Rust workflow reads: the handoff log's notes, the top-level
# docs and Track Polish (its own workflow checks it). A change made only of these skips the
# Rust jobs, which cost about an hour of runner time per PR.
RUST_UNREAD='^(claude_log/.+\.md$|[^/]+\.md$|blender_plus/|\.github/workflows/blender-plus\.yml$)'
# Exceptions to RUST_UNREAD: notes that a script unit test reads, and the preset file the
# Rust core embeds at build time (`stb-core::performance::reserve`), so they still need the
# Rust workflow.
RUST_UNREAD_EXCEPT='^(claude_log/archive/slices/TEMPLATE\.md|blender_plus/presets/presets\.json)$'

# Reads paths on stdin (one per line) and prints the areas they touch, one per line.
areas_for_paths() {
  local paths area pattern
  paths=$(cat)
  for area in $AREAS; do
    case "$area" in
      godot) pattern=$AREA_GODOT ;;
      web) pattern=$AREA_WEB ;;
      blender) pattern=$AREA_BLENDER ;;
    esac
    if echo "$paths" | grep -Eq -- "$pattern"; then
      echo "$area"
    fi
  done
}

# Reads paths on stdin (one per line) and prints "true" if the Rust workflow must check
# them (any path outside RUST_UNREAD, or one of its exceptions), else "false".
rust_needed() {
  local paths
  paths=$(cat)
  # Paths the Rust jobs read: those not in RUST_UNREAD, plus the exceptions.
  if echo "$paths" | grep -Ev -- "$RUST_UNREAD" | grep -q . ||
    echo "$paths" | grep -Eq -- "$RUST_UNREAD_EXCEPT"; then
    echo true
  else
    echo false
  fi
}

# Prints the paths that differ from base ref $1 (default origin/main): commits on this
# branch since it left the base, plus uncommitted and untracked files. Fails when the
# base is unknown, so a caller can fall back to checking everything.
changed_paths() {
  local base=${1:-origin/main} fork
  fork=$(git merge-base "$base" HEAD 2>/dev/null) || {
    echo "changed_paths: cannot find '$base'; fetch it or name another base" >&2
    return 1
  }
  {
    git diff --name-only "$fork" HEAD
    git diff --name-only HEAD
    git ls-files --others --exclude-standard
  } | sort -u
}

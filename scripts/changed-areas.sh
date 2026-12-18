#!/usr/bin/env bash
# Prints which parts of the project this branch changes (godot, web, blender), one per line, so
# checks that only matter to a part can be skipped when it is untouched.
# Usage: scripts/changed-areas.sh [base ref]          (default: origin/main)
#        scripts/changed-areas.sh --rust [base ref]   "true" if the Rust workflow must run
# If the base cannot be found it prints every area (or "true"), so nothing is skipped by mistake.
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck source=scripts/lib/areas.sh
. scripts/lib/areas.sh

rust=0
if [ "${1:-}" = --rust ]; then
  rust=1
  shift
fi
if paths=$(changed_paths "${1:-origin/main}"); then
  if [ "$rust" -eq 1 ]; then
    echo "$paths" | rust_needed
  else
    echo "$paths" | areas_for_paths
  fi
elif [ "$rust" -eq 1 ]; then
  # Unknown base: be safe and run the Rust checks.
  echo true
else
  # Unknown base: be safe and report every area.
  echo "$AREAS" | tr ' ' '\n'
fi

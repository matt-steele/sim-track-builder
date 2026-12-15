#!/usr/bin/env bash
# Prints which parts of the project this branch changes (godot, web), one per line, so
# checks that only matter to a part can be skipped when it is untouched.
# Usage: scripts/changed-areas.sh [base ref]   (default: origin/main)
# If the base cannot be found it prints every area, so nothing is skipped by mistake.
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck source=scripts/lib/areas.sh
. scripts/lib/areas.sh

if paths=$(changed_paths "${1:-origin/main}"); then
  echo "$paths" | areas_for_paths
else
  # Unknown base: be safe and report every area.
  echo "$AREAS" | tr ' ' '\n'
fi

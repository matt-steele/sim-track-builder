#!/usr/bin/env bash
# Rewrites the slots library (.blend and library.json in assets/library/blend) in the
# pinned Blender. Run it when a slots group's graph or contract changes, after raising
# LIBRARY_VERSION in src/stb_plus/bake/library.py. Commit the folder afterwards.
#   scripts/assets/build_blend_library.sh [ROOT]
set -euo pipefail
cd "$(dirname "$0")/../.."
blender="${BLENDER:-$(scripts/blender/fetch.sh)}"
"$blender" -b --factory-startup --python-exit-code 1 \
  --python scripts/blender/build_library.py -- "$@"

#!/usr/bin/env bash
# Bake and export from an edited .blend, headlessly: phases 4 and 5 on the scene as it was
# left (the hand edits in its protected collection applied), writing the report beside it
# and the AC package in <blend folder>/<track id>/, replacing those from an earlier run.
#   scripts/blender/export.sh EDITED.blend [--document DOC.json] [--package TRACK.zip]
# The document and package are the ones the .blend was built from (it records them); name
# them only if the file moved. BLENDER may name the binary; otherwise the pinned one is fetched.
set -euo pipefail
cd "$(dirname "$0")/../.."
if [[ $# -lt 1 ]]; then
  echo "usage: scripts/blender/export.sh EDITED.blend [--document DOC.json] [--package TRACK.zip]" >&2
  exit 2
fi
blend="$(realpath "$1")"
shift
blender="${BLENDER:-$(scripts/blender/fetch.sh)}"
"$blender" -b --factory-startup "$blend" --python-exit-code 2 \
  --python scripts/blender/export_blend.py -- "$@"

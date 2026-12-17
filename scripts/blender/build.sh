#!/usr/bin/env bash
# Builds a .blend headlessly: validates the document against the pinned contract,
# then runs the Blender stage. Writes OUT.blend, OUT.report.json and the AC package
# in <OUT folder>/<track id>/, replacing those from an earlier run.
#   scripts/blender/build.sh DOCUMENT.json PACKAGE.zip OUT.blend [--no-bake] [--terrain ARTEFACT_DIR]
#     [--region R] [--bands B] [--preset low|medium|high] [--skip STAGE,...]   (as stb-plus export)
# BLENDER may name the binary; otherwise the pinned one is fetched into .blender/.
set -euo pipefail
cd "$(dirname "$0")/../.."
if [[ $# -lt 3 ]]; then
  echo "usage: scripts/blender/build.sh DOCUMENT.json PACKAGE.zip OUT.blend [--no-bake]" >&2
  exit 2
fi
document="$1" package="$2" output="$3"
shift 3
stb-plus validate "$document"
blender="${BLENDER:-$(scripts/blender/fetch.sh)}"
"$blender" -b --factory-startup --python-exit-code 2 \
  --python scripts/blender/build_blend.py -- \
  --document "$document" --package "$package" --output "$output" "$@"

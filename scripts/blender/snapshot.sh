#!/usr/bin/env bash
# Renders the visual check's pictures of a built .blend (flat colours, no AA, fixed
# size) into OUT_DIR. Needs a GL driver; on a headless Linux box that is Mesa's
# software llvmpipe (packages libegl1 and libgl1-mesa-dri).
#   scripts/blender/snapshot.sh DOCUMENT.json BUILT.blend OUT_DIR
# BLENDER may name the binary; otherwise the pinned one is fetched into .blender/.
set -euo pipefail
cd "$(dirname "$0")/../.."
if [[ $# -ne 3 ]]; then
  echo "usage: scripts/blender/snapshot.sh DOCUMENT.json BUILT.blend OUT_DIR" >&2
  exit 2
fi
document="$1" blend="$2" out="$3"
blender="${BLENDER:-$(scripts/blender/fetch.sh)}"
"$blender" -b "$blend" --python-exit-code 2 \
  --python scripts/blender/snapshot_blend.py -- --document "$document" --out "$out"

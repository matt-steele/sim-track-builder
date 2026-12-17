#!/usr/bin/env bash
# Renders textured previews of an AC package (what AC loads: visible meshes at the
# nearest LOD with their own textures) from the document's aerial and chase views,
# with EEVEE. Needs a GL driver; on a headless Linux box Mesa's software llvmpipe.
#   scripts/blender/preview.sh DOCUMENT.json PACKAGE_FOLDER_OR_ZIP OUT_DIR [--size WxH] [--samples N]
# BLENDER may name the binary; otherwise the pinned one is fetched into .blender/.
set -euo pipefail
cd "$(dirname "$0")/../.."
if [[ $# -lt 3 ]]; then
  echo "usage: scripts/blender/preview.sh DOCUMENT.json PACKAGE OUT_DIR [--size WxH] [--samples N]" >&2
  exit 2
fi
document="$1" package="$2" out="$3"
shift 3
blender="${BLENDER:-$(scripts/blender/fetch.sh)}"
"$blender" -b --factory-startup --python-exit-code 2 \
  --python scripts/blender/preview_package.py -- \
  --document "$document" --package "$package" --out "$out" "$@"

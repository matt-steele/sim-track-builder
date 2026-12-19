#!/usr/bin/env bash
# Rebuilds the photoreal scatter pack from its recipe: downloads the Poly Haven scans,
# bakes rocks and renders plant cards in the pinned Blender, then writes the pack.
#   scripts/assets/build_scatter_pack.sh [PACK] [WORK]
# PACK defaults to assets/packs/tier2_scatter_desert, WORK to .cache/scatter-assets.
# The ground decal atlas is drawn last (no Blender, seconds). Takes a few minutes on a CPU. Commit the pack folder afterwards.
set -euo pipefail
cd "$(dirname "$0")/../.."
pack="${1:-assets/packs/tier2_scatter_desert}"
work="${2:-.cache/scatter-assets}"
blender="${BLENDER:-$(scripts/blender/fetch.sh)}"
mkdir -p "$work"
python scripts/assets/build_scatter_pack.py fetch "$pack" "$work"
"$blender" -b --factory-startup --python scripts/blender/build_scatter_assets.py -- "$pack" "$work"
python scripts/assets/build_scatter_pack.py pack "$pack" "$work"
python scripts/assets/build_decal_atlas.py "$pack"

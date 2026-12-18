#!/usr/bin/env bash
# Rebuilds a terrain pack's baked layers from their recipes: downloads the Poly Haven
# scans they lie on, bakes the litter geometry in the pinned Blender, then encodes them.
#   scripts/assets/build_ground_pack.sh PACK [WORK] [ROLE...]
# WORK defaults to .cache/ground-layers/<pack>. About 2 to 4 minutes a layer on a CPU.
# Commit the pack folder afterwards.
set -euo pipefail
cd "$(dirname "$0")/../.."
pack="$1"
work="${2:-.cache/ground-layers/$(basename "$pack")}"
shift $(( $# > 1 ? 2 : 1 ))
blender="${BLENDER:-$(scripts/blender/fetch.sh)}"
mkdir -p "$work"
python scripts/assets/build_ground_pack.py fetch "$pack" "$work"
"$blender" -b --factory-startup --python-exit-code 1 \
  --python scripts/blender/build_ground_layers.py -- "$pack" "$work" "$@"
python scripts/assets/build_ground_pack.py pack "$pack" "$work" "$@"

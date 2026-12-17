#!/usr/bin/env bash
# Opens Blender with the Track Polish panel (3D view sidebar, N key, "Track Polish" tab):
# pick an editor export, make the choices, Build, look around, Export to AC.
#   scripts/blender/ui.sh [DOCUMENT.json]
# BLENDER may name the binary; otherwise the pinned one is fetched into .blender/.
# On Windows: scripts\blender\ui.bat.
set -euo pipefail
cd "$(dirname "$0")/../.."
blender="${BLENDER:-$(scripts/blender/fetch.sh)}"
args=()
if [[ $# -ge 1 ]]; then
  args=(-- --document "$1")
fi
exec "$blender" --python scripts/blender/track_polish.py "${args[@]}"

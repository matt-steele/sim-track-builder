#!/usr/bin/env bash
# Fails when the runtime add-on breaks its layer rules (scripts/lib/addon-layers.sh).
# Usage: scripts/check-addon-layers.sh [addon dir]   (default: godot/addons/stbg_runtime)
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=scripts/lib/addon-layers.sh
. "$here/lib/addon-layers.sh"

dir="${1:-$here/../godot/addons/stbg_runtime}"
[ -d "$dir" ] || { echo "no add-on folder at $dir" >&2; exit 2; }
violations="$(layer_violations "$dir")"
if [ -n "$violations" ]; then
  echo "$violations" >&2
  exit 1
fi
echo "addon layers ok"

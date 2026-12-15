#!/usr/bin/env bash
# Makes the macOS menu bar show "Sim Track Builder" instead of "Godot" for a Godot.app
# you run the app or editor from (release bundles are already branded by package.sh).
# Edits the app in place, so point it at a copy you use for this project.
# Usage: scripts/brand-macos-app.sh /path/to/Godot.app [display_name]
set -euo pipefail
# shellcheck source=scripts/lib/release.sh
. "$(dirname "$0")/lib/release.sh"
brand_macos_app "${1:?usage: $0 <Godot.app> [display_name]}" ${2:+"$2"}
echo "branded ${1}"

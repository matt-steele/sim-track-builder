#!/usr/bin/env bash
# Helpers for the .stbg viewer project in viewer/ (STBG-23). The viewer shares the add-ons in
# godot/addons through links, so the code lives once. Sourced by scripts/run-godot-tests.sh and
# scripts/tests/test-viewer.sh. Windows links the same folders with junctions (scripts/windows/launch-viewer.ps1).

# The add-ons the viewer links in, one folder name per word.
VIEWER_ADDONS="stbg_runtime stbg_viewer"

# Links every viewer add-on from the Godot project folder $2 into the viewer project folder $1,
# replacing a stale link. Prints nothing; returns non-zero when an add-on folder is missing.
# Usage: link_viewer_addons <viewer dir> <godot dir>
link_viewer_addons() {
  local viewer="$1" godot="$2" addon
  mkdir -p "$viewer/addons"
  for addon in $VIEWER_ADDONS; do
    # A missing source is a setup error, not something to skip silently.
    [ -d "$godot/addons/$addon" ] || { echo "missing add-on $godot/addons/$addon" >&2; return 1; }
    rm -f "$viewer/addons/$addon"
    ln -s "$(cd "$godot/addons/$addon" && pwd)" "$viewer/addons/$addon"
  done
}

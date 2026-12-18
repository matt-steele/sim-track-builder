#!/usr/bin/env bash
# Visual regression check: exports the test tracks, draws each in Godot (Compatibility /
# GLES3, software GL under xvfb) and the editor screen, and compares the pictures with the
# same pictures drawn from the base commit. No pictures are committed: CI draws the base
# commit's pictures (or restores the ones it kept from main) and passes the folder here.
#
# Usage: scripts/visual-check.sh <godot binary> <folder with stb-export> <work folder>
#                                [--base <folder of the base commit's pictures>] [--allow-changes]
#   --base           compare with these pictures; a difference fails the run. Without it the
#                    pictures are only drawn (main's run), and kept in <work>/out/actual.
#   --allow-changes  for a change that says it alters the picture: differences and new views
#                    are reported (diffs land in <work>/out/diff) but pass.
# The control must always fail: a different track under the oval's name is caught.
set -euo pipefail
usage="usage: $0 <godot> <bin dir> <work dir> [--base <dir>] [--allow-changes]"
godot=$(realpath "${1:?$usage}")
bin=${2:?$usage}
work=${3:?$usage}
shift 3
base="" allow=""
while [ $# -gt 0 ]; do
  case "$1" in
    --base) base=$(realpath "${2:?$usage}"); shift ;;
    --allow-changes) allow=--allow-changes ;;
    *) echo "$usage" >&2; exit 2 ;;
  esac
  shift
done
mkdir -p "$work"
work=$(realpath "$work")
layout_fixture=crates/stb-validate/tests/fixtures/square-circuit.stbtrack
# A fixed virtual screen big enough for the editor window.
screen="-screen 0 1280x800x24"
# Without a base the pictures are drawn into a scratch folder, and the control compares with it.
draw_only=""
if [ -z "$base" ]; then
  draw_only=--update
  base="$work/drawn"
fi

mkdir -p "$work/exports"
"$bin/stb-export" oval --out "$work/exports" --id oval_right --turn right
"$bin/stb-export" layout --file "$layout_fixture" --out "$work/exports" --id square_circuit

# Runs the check from the Godot project folder; extra arguments are passed on.
run_check() {
  local out=$1; shift
  (cd godot && xvfb-run -a -s "$screen" "$godot" --path . --rendering-driver opengl3 \
    --script res://visual/visual_check.gd -- --base "$base" --out "$out" "$@")
}

# Step 1: draw and compare (or only draw).
run_check "$work/out" ${draw_only:+"$draw_only"} ${allow:+"$allow"} --ui \
  --track "$work/exports/oval_right" --track "$work/exports/square_circuit"

# Step 2: the check must be able to fail, whatever the change says about the picture.
mkdir -p "$work/wrong"
rm -rf "$work/wrong/oval_right"
cp -R "$work/exports/square_circuit" "$work/wrong/oval_right"
mv "$work/wrong/oval_right/square_circuit.kn5" "$work/wrong/oval_right/oval_right.kn5"
if run_check "$work/wrong-out" --track "$work/wrong/oval_right"; then
  echo "The check passed a deliberately wrong picture" >&2
  exit 1
fi
echo "The check caught a deliberately wrong track, as it must."

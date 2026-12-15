#!/usr/bin/env bash
# Visual regression check: exports the test tracks, draws each in Godot (Compatibility /
# GLES3, software GL under xvfb) and the editor screen, and compares the pictures with the
# goldens in godot/tests/golden. Differences fail the run; actual and diff pictures land in
# the output folder. Pass --update as the last argument to rewrite the goldens instead.
# Usage: scripts/visual-check.sh <godot binary> <folder with stb-export> <work folder> [--update]
set -euo pipefail
godot=$(realpath "${1:?usage: $0 <godot> <bin dir> <work dir> [--update]}")
bin=${2:?usage: $0 <godot> <bin dir> <work dir> [--update]}
work=${3:?usage: $0 <godot> <bin dir> <work dir> [--update]}
mkdir -p "$work"
work=$(realpath "$work")
mode=${4:-}
layout_fixture=crates/stb-validate/tests/fixtures/square-circuit.stbtrack
golden=tests/golden
# A fixed virtual screen big enough for the editor window.
screen="-screen 0 1280x800x24"

mkdir -p "$work/exports"
"$bin/stb-export" oval --out "$work/exports" --id oval_right --turn right
"$bin/stb-export" layout --file "$layout_fixture" --out "$work/exports" --id square_circuit

# Runs the check from the Godot project folder; extra arguments are passed on.
run_check() {
  local out=$1; shift
  (cd godot && xvfb-run -a -s "$screen" "$godot" --path . --rendering-driver opengl3 \
    --script res://visual/visual_check.gd -- --golden "$golden" --out "$out" "$@")
}

run_check "$work/out" ${mode:+"$mode"} --ui \
  --track "$work/exports/oval_right" --track "$work/exports/square_circuit"

# The check must be able to fail: a different track under the golden's name has to be caught.
if [ -z "$mode" ]; then
  mkdir -p "$work/wrong"
  rm -rf "$work/wrong/oval_right"
  cp -r "$work/exports/square_circuit" "$work/wrong/oval_right"
  mv "$work/wrong/oval_right/square_circuit.kn5" "$work/wrong/oval_right/oval_right.kn5"
  if run_check "$work/wrong-out" --track "$work/wrong/oval_right"; then
    echo "The check passed a deliberately wrong picture" >&2
    exit 1
  fi
  echo "The check caught a deliberately wrong track, as it must."
fi

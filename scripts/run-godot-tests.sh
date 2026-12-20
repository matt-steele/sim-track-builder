#!/usr/bin/env bash
# Runs the headless Godot smoke test or GDScript unit tests and fails on any script
# or engine error line in the output, not only on the exit code (B-10).
# Usage: scripts/run-godot-tests.sh <godot binary> smoke <output folder>
#        scripts/run-godot-tests.sh <godot binary> unit
#        scripts/run-godot-tests.sh <godot runtime binary> runtime <work folder>
#        scripts/run-godot-tests.sh <godot runtime binary> viewer <work folder>
# The runtime suite builds every .stbg fixture and loads each with the runtime add-on, on the
# runtime Godot release (scripts/fetch-godot.sh ... runtime).
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=scripts/lib/godot-log.sh
. "$here/lib/godot-log.sh"
# shellcheck source=scripts/lib/viewer.sh
. "$here/lib/viewer.sh"

godot=${1:?usage: $0 <godot> smoke <out dir> | unit | runtime <work dir>}
suite=${2:?usage: $0 <godot> smoke <out dir> | unit | runtime <work dir>}
project="$here/../godot"
log="$(mktemp "${TMPDIR:-/tmp}/stb-godot-log.XXXXXX")"
trap 'rm -f "$log"' EXIT

case "$suite" in
  smoke)
    out=${3:?usage: $0 <godot> smoke <out dir>}
    godot_run_checked "$log" "$godot" --headless --path "$project" --script res://tests/smoke.gd -- "$out"
    ;;
  unit)
    godot_run_checked "$log" "$godot" --headless --path "$project" --script res://tests/run_tests.gd
    ;;
  runtime)
    work=${3:?usage: $0 <godot> runtime <work dir>}
    godot_run_checked "$log" "$godot" --headless --path "$project" --script res://tests/runtime_check.gd -- "$here/../docs/stbg" "$work"
    ;;
  viewer)
    # Opens a fixture package in the .stbg viewer project (STBG-23) on the runtime Godot.
    work=${3:?usage: $0 <godot> viewer <work dir>}
    link_viewer_addons "$here/../viewer" "$project"
    godot_run_checked "$log" "$godot" --headless --path "$here/../viewer" --quit-after 5 -- "$work/example_0.3.0.stbg"
    ;;
  *)
    echo "unknown suite '$suite' (smoke, unit, runtime or viewer)" >&2
    exit 2
    ;;
esac

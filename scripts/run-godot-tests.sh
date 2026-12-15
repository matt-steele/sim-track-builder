#!/usr/bin/env bash
# Runs the headless Godot smoke test or GDScript unit tests and fails on any script
# or engine error line in the output, not only on the exit code (B-10).
# Usage: scripts/run-godot-tests.sh <godot binary> smoke <output folder>
#        scripts/run-godot-tests.sh <godot binary> unit
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=scripts/lib/godot-log.sh
. "$here/lib/godot-log.sh"

godot=${1:?usage: $0 <godot> smoke <out dir> | unit}
suite=${2:?usage: $0 <godot> smoke <out dir> | unit}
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
  *)
    echo "unknown suite '$suite' (smoke or unit)" >&2
    exit 2
    ;;
esac

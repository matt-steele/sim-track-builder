#!/usr/bin/env bash
# Times how long the editor takes to show an edit (T-161): opens a track in the real
# editor window, headless, and measures a selection and an edit on the map and an
# edit with the 3D preview showing (godot/tests/perf/edit_timing.gd; best of 10 each).
# With no track it uses the 5 km reference circuit filled with default kerbs and
# drivable areas, and holds the map edit against a budget: over the budget warns,
# over the failure limit (headroom for a slow shared runner) fails.
# Usage: scripts/time-edit.sh <godot binary> [track.stbtrack]
# Environment: EDIT_BUDGET_MS (default 50), EDIT_FAIL_MS (default 150).
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=scripts/lib/godot-log.sh
. "$here/lib/godot-log.sh"
# shellcheck source=scripts/lib/edit-timing.sh
. "$here/lib/edit-timing.sh"

godot=${1:?usage: $0 <godot> [track.stbtrack]}
project="$here/../godot"
budget_ms=${EDIT_BUDGET_MS:-50}
fail_ms=${EDIT_FAIL_MS:-150}
summary=${GITHUB_STEP_SUMMARY:-/dev/null}
# A given track is timed as it is; the reference circuit is filled first.
if [ $# -ge 2 ]; then
  track_args=("$(realpath "$2")")
  what="$(basename "$2")"
else
  track_args=("$(realpath "$here/../crates/stb-validate/tests/fixtures/large-circuit.stbtrack")" --crowd)
  what="the 5 km circuit with default kerbs and areas"
fi

# Run quietly, then judge the log as the test runner does (B-10).
log="$(mktemp "${TMPDIR:-/tmp}/stb-edit-timing.XXXXXX")"
trap 'rm -f "$log"' EXIT
status=0
"$godot" --headless --path "$project" --script res://tests/perf/edit_timing.gd -- "${track_args[@]}" >"$log" 2>&1 || status=$?
godot_judge "$log" "$status"
line=$(timing_line "$log") || { echo "No timing line in the Godot output" >&2; exit 1; }
edit_ms=$(timing_ms "$line" map_edit_ms)

report="Edit timing on ${what}: ${line#"$EDIT_TIMING_PREFIX" } (map edit budget ${budget_ms} ms, fails over ${fail_ms} ms)"
echo "$report"
{ echo "## Edit time (T-161)"; echo; echo "$report"; echo; } >> "$summary"
case "$(timing_verdict "$edit_ms" "$budget_ms" "$fail_ms")" in
  fail)
    echo "::error::An edit on the map took ${edit_ms} ms to show, over the ${fail_ms} ms limit (T-161)."
    exit 1
    ;;
  warn) echo "::warning::An edit on the map took ${edit_ms} ms to show, over the ${budget_ms} ms budget (T-161)." ;;
esac

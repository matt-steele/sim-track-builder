#!/usr/bin/env bash
# Times the export of the 5 km reference circuit (T-029, MESH-5): the best of a few
# runs must come in under the budget, so a slow change fails the pull request.
# The circuit has elevation, profile slices, drivable areas and land terrain points,
# so every stage of the export is timed. The time includes writing the files.
# Uses GNU date (%N), so it runs on the Linux CI runner.
# Usage: scripts/time-export.sh <folder with stb-export> <output folder>
# Environment: EXPORT_BUDGET_MS (default 1000), EXPORT_TIMING_RUNS (default 5).
set -euo pipefail
bin=${1:?usage: $0 <bin dir> <out dir>}
out=${2:?usage: $0 <bin dir> <out dir>}
fixture=crates/stb-validate/tests/fixtures/large-circuit.stbtrack
budget_ms=${EXPORT_BUDGET_MS:-1000}
runs=${EXPORT_TIMING_RUNS:-5}
summary=${GITHUB_STEP_SUMMARY:-/dev/null}
mkdir -p "$out"

# The best run is the fairest measure on a shared runner: noise only ever adds time.
best_ms=
times=()
for _ in $(seq "$runs"); do
  start_ns=$(date +%s%N)
  report=$("$bin/stb-export" layout --file "$fixture" --out "$out" --id large_circuit)
  end_ns=$(date +%s%N)
  ms=$(((end_ns - start_ns) / 1000000))
  times+=("$ms")
  if [ -z "$best_ms" ] || [ "$ms" -lt "$best_ms" ]; then best_ms=$ms; fi
done

line="Export of the 5 km circuit: best ${best_ms} ms of ${runs} runs (${times[*]} ms), budget ${budget_ms} ms. ${report}"
echo "$line"
{ echo "## Export time (T-029)"; echo; echo "$line"; echo; } >> "$summary"
if [ "$best_ms" -gt "$budget_ms" ]; then
  echo "::error::The 5 km circuit took ${best_ms} ms to export, over the ${budget_ms} ms budget (T-029)."
  exit 1
fi

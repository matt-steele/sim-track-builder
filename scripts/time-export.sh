#!/usr/bin/env bash
# Times the export of the 5 km reference circuit (T-029, MESH-5): the best of a few
# runs over the 1 s requirement warns, and over the failure limit (1.5x, headroom for
# a slow shared runner) fails the pull request.
# The circuit has elevation, profile slices, drivable areas and land terrain points,
# so every stage of the export is timed. The time includes writing the files.
# Uses GNU date (%N), so it runs on the Linux CI runner.
# Usage: scripts/time-export.sh <folder with stb-export> <output folder>
# Environment: EXPORT_BUDGET_MS (the requirement, default 1000), EXPORT_FAIL_MS (default 1500),
# EXPORT_TIMING_RUNS (default 5).
set -euo pipefail
bin=${1:?usage: $0 <bin dir> <out dir>}
out=${2:?usage: $0 <bin dir> <out dir>}
fixture=crates/stb-validate/tests/fixtures/large-circuit.stbtrack
budget_ms=${EXPORT_BUDGET_MS:-1000}
fail_ms=${EXPORT_FAIL_MS:-1500}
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

line="Export of the 5 km circuit: best ${best_ms} ms of ${runs} runs (${times[*]} ms), budget ${budget_ms} ms (fails over ${fail_ms} ms). ${report}"
echo "$line"
{ echo "## Export time (T-029)"; echo; echo "$line"; echo; } >> "$summary"
if [ "$best_ms" -gt "$fail_ms" ]; then
  echo "::error::The 5 km circuit took ${best_ms} ms to export, over the ${fail_ms} ms limit (T-029)."
  exit 1
fi
if [ "$best_ms" -gt "$budget_ms" ]; then
  echo "::warning::The 5 km circuit took ${best_ms} ms to export, over the ${budget_ms} ms requirement (MESH-5)."
fi

#!/usr/bin/env bash
# Exports every test track and checks each with stb-validate.
# The oval (both directions) and a closed layout must pass; each preset is exported
# and checked too once the exporter accepts it (today they are open sections, so they
# are listed as skipped). In GitHub Actions the findings become annotations and a
# summary table on the job's page.
# Usage: scripts/validate-exports.sh <folder with stb-export and stb-validate> <output folder>
set -euo pipefail
bin=${1:?usage: $0 <bin dir> <out dir>}
out=${2:?usage: $0 <bin dir> <out dir>}
layout_fixture=crates/stb-validate/tests/fixtures/square-circuit.stbtrack
hilly_fixture=crates/stb-validate/tests/fixtures/hilly-circuit.stbtrack
profiled_fixture=crates/stb-validate/tests/fixtures/profiled-circuit.stbtrack
runoff_fixture=crates/stb-validate/tests/fixtures/runoff-circuit.stbtrack
terrain_fixture=crates/stb-validate/tests/fixtures/terrain-circuit.stbtrack
summary=${GITHUB_STEP_SUMMARY:-/dev/null}
format=text
if [ -n "${GITHUB_ACTIONS:-}" ]; then format=github; fi
mkdir -p "$out"

# Tracks that must export and validate.
"$bin/stb-export" oval --out "$out" --id oval_right --turn right
"$bin/stb-export" oval --out "$out" --id oval_left --turn left
"$bin/stb-export" layout --file "$layout_fixture" --out "$out" --id square_circuit
# The same circuit with elevation points: hills, a banked stretch and a dip (T-018).
"$bin/stb-export" layout --file "$hilly_fixture" --out "$out" --id hilly_circuit
# The hilly circuit with profile slices: crowned straights, cambered corners.
"$bin/stb-export" layout --file "$profiled_fixture" --out "$out" --id profiled_circuit
# The hilly circuit with drivable off-track areas: gravel behind runoff, sand, grass.
"$bin/stb-export" layout --file "$runoff_fixture" --out "$out" --id runoff_circuit
# The runoff circuit with land terrain points: an infield hill, an outside hill and a dip.
"$bin/stb-export" layout --file "$terrain_fixture" --out "$out" --id terrain_circuit
tracks=("$out/oval_right" "$out/oval_left" "$out/square_circuit" "$out/hilly_circuit"
  "$out/profiled_circuit" "$out/runoff_circuit" "$out/terrain_circuit")

# Presets join automatically once they export. The only accepted refusal is an open
# (unclosed) layout; any other export failure is a regression and fails the job.
open_layout="close the track into a circuit first"
echo "## AC1 export validator" >> "$summary"
for preset in presets/tracks/*.stbtrack; do
  # AC track ids are lowercase a-z, 0-9 and _, at most 32 characters.
  id="preset_$(basename "$preset" .stbtrack | tr 'A-Z' 'a-z' | tr -c 'a-z0-9\n' '_')"
  id="${id:0:32}"
  if reason=$("$bin/stb-export" layout --file "$preset" --out "$out" --id "$id" 2>&1); then
    tracks+=("$out/$id")
  elif [[ "$reason" != *"$open_layout"* ]]; then
    echo "Export of $preset failed: $reason"
    exit 1
  else
    echo "Skipped $preset: ${reason##*: }"
    echo "- Skipped \`$preset\`: ${reason##*: }" >> "$summary"
  fi
done
echo >> "$summary"

"$bin/stb-validate" --format "$format" --summary "$summary" "${tracks[@]}"

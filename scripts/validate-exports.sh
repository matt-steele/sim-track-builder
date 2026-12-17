#!/usr/bin/env bash
# Exports every test track and checks each with stb-validate.
# The oval (both directions), the closed layout fixtures, the point-to-point hillclimb
# and every preset (auto-closed) must pass. In GitHub Actions the findings become annotations and a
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
terrain_curve_fixture=crates/stb-validate/tests/fixtures/terrain-curve-circuit.stbtrack
relief_fixture=crates/stb-validate/tests/fixtures/relief-circuit.stbtrack
ground_import_fixture=crates/stb-validate/tests/fixtures/ground-import-circuit.stbtrack
large_fixture=crates/stb-validate/tests/fixtures/large-circuit.stbtrack
long_verge_fixture=crates/stb-validate/tests/fixtures/long-verge-circuit.stbtrack
walls_fixture=crates/stb-validate/tests/fixtures/walls-circuit.stbtrack
trees_fixture=crates/stb-validate/tests/fixtures/trees-circuit.stbtrack
kerb_fixture=crates/stb-validate/tests/fixtures/kerb-circuit.stbtrack
grid_fixture=crates/stb-validate/tests/fixtures/grid-circuit.stbtrack
grid_nudge_fixture=crates/stb-validate/tests/fixtures/grid-nudge-circuit.stbtrack
sector_fixture=crates/stb-validate/tests/fixtures/sector-circuit.stbtrack
timing_line_fixture=crates/stb-validate/tests/fixtures/timing-line-circuit.stbtrack
band_fixture=crates/stb-validate/tests/fixtures/band-circuit.stbtrack
beside_fixture=crates/stb-validate/tests/fixtures/beside-grid-circuit.stbtrack
steep_fixture=crates/stb-validate/tests/fixtures/steep-circuit.stbtrack
legacy_chicane_fixture=crates/stb-validate/tests/fixtures/legacy-chicane-circuit.stbtrack
laguna_fixture=crates/stb-validate/tests/fixtures/laguna-seca-circuit.stbtrack
overpass_fixture=crates/stb-validate/tests/fixtures/overpass-circuit.stbtrack
overpass_hill_fixture=crates/stb-validate/tests/fixtures/overpass-hill-circuit.stbtrack
hillclimb_fixture=crates/stb-validate/tests/fixtures/hillclimb-point-to-point.stbtrack
pit_crossing_fixture=crates/stb-validate/tests/fixtures/pit-crossing-circuit.stbtrack
aurelia_cape_fixture=crates/stb-validate/tests/fixtures/aurelia-cape-circuit.stbtrack
aurelia_hillclimb_fixture=crates/stb-validate/tests/fixtures/aurelia-hillclimb.stbtrack
cholla_fixture=crates/stb-validate/tests/fixtures/cholla-pit-circuit.stbtrack
cholla_flat_fixture=crates/stb-validate/tests/fixtures/cholla-flat-pit-circuit.stbtrack
cholla_verge_fixture=crates/stb-validate/tests/fixtures/cholla-verge-circuit.stbtrack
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
# The terrain circuit with terrain curves: a ridge crossing the first straight into the
# infield hill, and a valley outside the last straight. The land must still meet the road.
"$bin/stb-export" layout --file "$terrain_curve_fixture" --out "$out" --id terrain_curve_circuit
# The terrain circuit with 30 m of generated relief over its hills (T-042): the land
# must still meet the road and the areas with no gaps.
"$bin/stb-export" layout --file "$relief_fixture" --out "$out" --id relief_circuit
# The terrain circuit on about 40 m of real ground imported from a GeoTIFF (T-058): the
# land must still meet the road and the areas with no gaps.
"$bin/stb-export" layout --file "$ground_import_fixture" --out "$out" --id ground_import_circuit
# The terrain circuit stretched to 5 km with profile slices: the export timing track (T-029).
"$bin/stb-export" layout --file "$large_fixture" --out "$out" --id large_circuit
# The large circuit with its grass verge stretched to 690 m along a straight (T-088):
# a long straight seam once left gaps against the road that ground-gaps reports.
"$bin/stb-export" layout --file "$long_verge_fixture" --out "$out" --id long_verge_circuit
# The terrain circuit with the default kerbs, one a 15 cm ramp, one flat and one 2.5 m
# wide (T-020): kerb meshes must meet the road with no gaps.
"$bin/stb-export" layout --file "$kerb_fixture" --out "$out" --id kerb_circuit
# A circuit saved before chicanes were removed (U-37): its chicane opens as two corners and
# the kerbs, walls, elevation, areas, sector lines and pit lane round it must still export.
"$bin/stb-export" layout --file "$legacy_chicane_fixture" --out "$out" --id legacy_chicane
# The terrain circuit with walls of every kind (T-022): a tyre wall behind the gravel,
# concrete over the hills, Armco over the start line and a catch fence.
"$bin/stb-export" layout --file "$walls_fixture" --out "$out" --id walls_circuit
# The walls circuit with four tree bands (T-043): in the open, behind a concrete wall,
# behind the catch fence and round two corners. Trees are visual only, so no check sees them as ground.
"$bin/stb-export" layout --file "$trees_fixture" --out "$out" --id trees_circuit
# The terrain circuit with a designed grid (T-023): nine slots three abreast, pole on the
# right, and six pit boxes left of the road, all standing on the hilly land.
"$bin/stb-export" layout --file "$grid_fixture" --out "$out" --id grid_circuit
# The same grid with single slots and boxes moved by hand (T-090).
"$bin/stb-export" layout --file "$grid_nudge_fixture" --out "$out" --id grid_nudge_circuit
# The square circuit with its two sector lines placed by hand (T-024): one mid-straight,
# one mid-corner, so the AC_TIME_1 and AC_TIME_2 gates are not at the automatic thirds.
"$bin/stb-export" layout --file "$sector_fixture" --out "$out" --id sector_circuit
# The same circuit starting on its first straight and timed on its third, with a sector
# line counted from the timing line (T-140): gate 0 is away from the grid.
"$bin/stb-export" layout --file "$timing_line_fixture" --out "$out" --id timing_line_circuit
# The hilly circuit with verge bands made by the band tool (T-021): grass either side
# of a straight, gravel round a corner and asphalt through the start line.
"$bin/stb-export" layout --file "$band_fixture" --out "$out" --id band_circuit
# The terrain circuit with its six pit boxes starting 40 m behind the start line, beside
# the grid (T-074), so a dozen slots fit with little room ahead of the line.
"$bin/stb-export" layout --file "$beside_fixture" --out "$out" --id beside_grid_circuit
# A 120 m-straight circuit climbing 40 m in a few hundred metres (T-110): the road-shape
# grade warning is expected; the land must still meet the road with no gaps (ground-gaps).
"$bin/stb-export" layout --file "$steep_fixture" --out "$out" --id steep_circuit
# Laguna Seca as built in the usability run (T-143, T-144): 61 elements, 55 m of climb,
# default areas round every corner. Those outside the Andretti Hairpin's two back-to-back
# apexes overlap three deep, which crashed the ground triangulation; its pit lane merges
# over the road's crown, which left steps where the two met.
"$bin/stb-export" layout --file "$laguna_fixture" --out "$out" --id laguna_circuit
# A figure-eight whose second straight crosses the first on an 8 m bridge (T-129): the
# land runs on under the deck, following the lower road, with no gaps at the deck's edges.
"$bin/stb-export" layout --file "$overpass_fixture" --out "$out" --id overpass_circuit
# The same with the deck climbing past the crossing and a hill beside one end, so the
# land meets the deck at grade there and passes clear under it at the crossing.
"$bin/stb-export" layout --file "$overpass_hill_fixture" --out "$out" --id overpass_hill_circuit
# A stadium whose pit exit swings out, climbs and crosses over the start straight on a
# 5.5 m bridge to join its far edge (T-086): the land runs on under the pit lane's deck.
"$bin/stb-export" layout --file "$pit_crossing_fixture" --out "$out" --id pit_crossing_circuit
# A point-to-point hillclimb climbing 32 m through four corners (T-071): an open road
# timed by AC_AB_START and AC_AB_FINISH gates with no lap gate, and an open AI line.
"$bin/stb-export" layout --file "$hillclimb_fixture" --out "$out" --id hillclimb_point_to_point
# The Aurelia showcase tracks with their default drivable areas (T-194): a gravel trap and
# asphalt run-off leaving the road together at a hairpin once left steps up to 19 cm.
"$bin/stb-export" layout --file "$aurelia_cape_fixture" --out "$out" --id aurelia_cape
"$bin/stb-export" layout --file "$aurelia_hillclimb_fixture" --out "$out" --id aurelia_hillclimb
# Cholla Ridge (T-212, T-213; the photo left out): its pit entry joins the road inside the
# first corner's areas and its pit exit climbs a bridge, so the areas must end on the lane.
"$bin/stb-export" layout --file "$cholla_fixture" --out "$out" --id cholla_pit_circuit
# The same on flat natural ground with no areas (T-221): the land's tie once dropped from the
# deck's edge to the ground in one steep piece, leaving gaps of up to 9 cm at the bridge's ends.
"$bin/stb-export" layout --file "$cholla_flat_fixture" --out "$out" --id cholla_flat_pit_circuit
# Cholla Ridge as saved, with its verge band beside the pit lane's raised ramp (T-249): the
# band's edge once ran 0.28 m from the lane's, leaving a 7 cm gap in the land between.
"$bin/stb-export" layout --file "$cholla_verge_fixture" --out "$out" --id cholla_verge_circuit
# Default drivable areas (T-133): the square, hilly, steep and overpass circuits with a gravel trap
# and asphalt run-off outside every corner. They must export and pass like any other.
for fixture in "$layout_fixture" "$hilly_fixture" "$steep_fixture" "$overpass_fixture" \
  "$pit_crossing_fixture" "$cholla_fixture"; do
  id="areas_$(basename "$fixture" .stbtrack | tr -c 'a-z0-9\n' '_')"
  "$bin/stb-export" layout --file "$fixture" --out "$out" --id "$id" --default-areas
  default_area_tracks+=("$out/$id")
done
tracks=("$out/oval_right" "$out/oval_left" "$out/square_circuit" "$out/hilly_circuit"
  "$out/profiled_circuit" "$out/runoff_circuit" "$out/terrain_circuit" "$out/large_circuit"
  "$out/long_verge_circuit" "$out/kerb_circuit" "$out/walls_circuit" "$out/trees_circuit" "$out/grid_circuit"
  "$out/grid_nudge_circuit" "$out/sector_circuit" "$out/timing_line_circuit" "$out/band_circuit"
  "$out/beside_grid_circuit" "$out/steep_circuit" "$out/legacy_chicane" "$out/laguna_circuit"
  "$out/overpass_circuit" "$out/overpass_hill_circuit" "$out/pit_crossing_circuit"
  "$out/terrain_curve_circuit" "$out/relief_circuit" "$out/ground_import_circuit"
  "$out/hillclimb_point_to_point" "$out/aurelia_cape" "$out/aurelia_hillclimb"
  "$out/cholla_pit_circuit" "$out/cholla_flat_pit_circuit" "$out/cholla_verge_circuit"
  "${default_area_tracks[@]}")

# Every preset is an open section, so each is exported auto-closed (T-014): a corner,
# a straight and a corner join its ends. Every one must export and validate.
echo "## AC1 export validator" >> "$summary"
for preset in presets/tracks/*.stbtrack; do
  # AC track ids are lowercase a-z, 0-9 and _, at most 32 characters.
  id="preset_$(basename "$preset" .stbtrack | tr '[:upper:]' '[:lower:]' | tr -c 'a-z0-9\n' '_')"
  id="${id:0:32}"
  if ! report=$("$bin/stb-export" layout --file "$preset" --out "$out" --id "$id" --auto-close 2>&1); then
    echo "Export of $preset failed: $report"
    exit 1
  fi
  tracks+=("$out/$id")
  echo "- \`$preset\`: ${report%%$'\n'*}" >> "$summary"
  # The same preset again with default drivable areas (T-133), under a shorter id.
  area_id="a_${id:7:24}"
  if ! report=$("$bin/stb-export" layout --file "$preset" --out "$out" --id "$area_id" --auto-close --default-areas 2>&1); then
    echo "Export of $preset with default areas failed: $report"
    exit 1
  fi
  tracks+=("$out/$area_id")
done
echo >> "$summary"

"$bin/stb-validate" --format "$format" --summary "$summary" "${tracks[@]}"

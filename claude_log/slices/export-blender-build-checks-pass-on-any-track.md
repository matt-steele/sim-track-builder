# Export: Blender build checks pass on any track (TP-144)

**Done when:** The Blender build of a track with a pit lane, a spur and ribbed kerbs passes its road-fit, coverage and kerb checks, keeping the editor's surface with a warning wherever polished road or kerbs cannot cover it

**Status:** merged (PR #490)

## What exists now

The Blender build's three failing checks on Matt's Cholla run (19 Dec) are fixed for any track:

- Road fit: the lap road is conformed on the lap's own ROAD meshes first and falls back to
  kerbs and other road only where it finds none (`blender_plus/src/stb_plus/build/road_cover.py`
  `road_surfaces`, `core/surface_layers.py` `LayeredSurface`, `build/conform.py` `fallback`).
  The 0.010 m was two quad corners on the pit lane, which sits 2 cm up where it joins.
  Tolerance tests allow 0.1 mm for float rounding (`conform.within_tolerance`).
- Uncovered hidden road: every ROAD or PIT mesh the lap road does not cover (pit lane,
  joining roads, spurs, what the lap leaves of its own) is drawn by a copy of itself, the
  `LANE` run-off surface (`runoff/style.py`, `runoff/build.py` `lane_surface`,
  `road_cover.with_lanes`). A road mesh is hidden only where covered; otherwise it keeps
  drawing and `report.export.warnings` says so. The coverage check counts the copies.
- Kerbs: a kerb whose top cannot follow its physics (ribs: 0.020 m on Cholla) is left out,
  the editor's kerb keeps drawing, and a warning names it (`build/kerbs.py` `KerbReport.kept`).
- The editor's export console shows each line once (`godot/main.gd` `show_status_line`), and
  the AO bake no longer logs "Circular dependency" per road chunk (`blender/bake.py`
  `detached_outputs`).

Tests: `tests/test_build_road_cover.py` (A-to-B road, pit lane lifted 2 cm over the lap
edge, limiter zone and spur, end to end through the export checks), `test_surface_layers.py`,
`test_build_conform.py`, `test_build_kerbs.py`, `tests/blender/test_bake_road.py`,
`godot/tests/unit/test_main.gd`, `test_polish_pipeline_runner.gd`.

## Follow-ups

- Polished ribbed kerbs: carry the kerb ribs in the intermediate document (schema bump) so
  the Blender kerb builds them; until then ribbed kerbs keep the editor's kerb.
- The odd shadow in Matt's AC screenshot 3 was not diagnosed (needs its place on the lap).

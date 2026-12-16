# Track layout: point-to-point tracks (T-071)

**Done when:** A layout marked Point-to-point in the Track card exports as an A-to-B track (AC_AB_START and AC_AB_FINISH gates, no AC_TIME lap gate, an open AI line) that passes stb-validate; CI exports and validates a point-to-point fixture.

**Status:** in progress

## What exists now

- **Model (1/4):** `Document::is_point_to_point` / `set_point_to_point` and
  `Editor::set_point_to_point` (one undo step) in `editor/point_to_point.rs`, saved as
  `pointToPoint`. The layout stays open; Auto-close does nothing. `Centreline::open`
  (`track/centreline/open.rs`) is an open road; `Layout::open_centreline`
  (`layout/open_road.rs`) gives the layout from its start to its end.

- **Export (2/4):** `Editor::build_export` asks `prepare_road` (`editor/export/open_road.rs`)
  for the road: a point-to-point track gets the open road, its gates from
  `scene::open_ends` (`RoadEnds`, `FINISH_RUNOUT_M`, `START_MARGIN_M`) and an open AI
  line (`line::ai_open_centreline_on`). The scene builds open ribbons, places the
  markers round `SceneSpec::start_m` and writes `scene::ab_gates` instead of the lap's
  gates; the land meets the road's outline (`LandSources::add_open_kerbed`);
  `fast_lane.ai` uses the open writer; `ui_track.json` says point-to-point. Pit lanes and
  roads that cross themselves are refused for now.
- **Validator and CI (3/4):** `stb-validate` spots a point-to-point track by
  `AC_AB_START_L` (`checks::is_point_to_point`) and checks its gates, its open AI line and
  its grades on that basis. CI exports and validates
  `crates/stb-validate/tests/fixtures/hillclimb-point-to-point.stbtrack`.
- **Editor UI (4/4):** the Track card has a Point-to-point switch (`layout_panel.gd`,
  bridge `set_point_to_point`, `loop_state.point_to_point`); the length label says
  "point-to-point" and the gap warning stays quiet. The map draws the finish line where
  export puts it (`Editor::finish_s`, `StartMarks::finish_s`, `StartView::finish`) as a
  second checkered line with a "Finish" badge (`start_painter.gd`).

## Follow-ups

- A supervised drive in AC (Matt's PC): the A-to-B timer starts and stops, the cars
  spawn on the grid, the AI drives to the finish.
- Drag the finish line on the map, as the start line can be (it sits a fixed run-out
  before the road's end for now).
- Pit lanes and roads that cross themselves (overpasses) on point-to-point tracks.
- Sectors on point-to-point tracks (cleared for now) and the CLI's lap and "longest
  straight" wording for open roads.

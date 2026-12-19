# Track layout: point-to-point tracks (T-071)

**Done when:** A layout marked Point-to-point in the Track card exports as an A-to-B track (AC_AB_START and AC_AB_FINISH gates, no AC_TIME lap gate, an open AI line) that passes stb-validate; CI exports and validates a point-to-point fixture.

**Status:** merged (PRs #276, #277, #278, #279); the AC drive is queued for a supervised session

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
  second checkered line with a "Finish" badge (`start_painter.gd`). On a road that
  starts with a bend the map shows the start where export puts it.
- **Review fixes (2/4 to 4/4):** the AI line starts from rest and brakes to a stop at
  the road's end (`acdata::write_run`), and the finish leaves the run-out a car at full
  speed needs (`acdata::run_out_m`, `Editor::finish_runout_m`). Road wear follows the open
  run (`WearProfile::open`, `smoothed_open`). A road whose ends meet, such as a circuit
  just made point-to-point, is refused up front (`Editor::point_to_point_refusal`), and
  the Track card says why.

## Checkpoint (17 Dec): hotlap challenge crash

- Recheck of PR #447 on Matt's PC: practice, hotlap and race start on the grid and a timed run registers (the live timer shows nothing on an A-to-B track; AC limit, unconfirmed). **Hotlap challenge (Time Attack) still crashes** in `TimeAttack::TimeAttack` -> `evaluateTimeFromTrackSpline`, after "NO IDEAL LINE FOUND".
- Next slice (fresh thread): decode `data/ideal_line.ai` (version 3, see `AC1_FORMAT_NOTES.md`), write it for every export, validate, ask Matt to retest. Time-boxed; fallback is to mark Time Attack unsupported on point-to-point tracks (see DECISIONS.md).
- **Fix (17 Dec, continuation thread):** every export now writes `data/overlays.ini` (three checkpoints, `scene::time_attack_checkpoints`) and `data/ideal_line.ai` (version 3, `acdata::write_ideal_line`, from the start gate to the finish gate on a point-to-point road), in `export/files/session.rs`. Matt confirmed a hand-built Aurelia with this layout loads in hotlap challenge; the closed test circuit crashed without an ideal line, so circuits need it too. Recheck the exporter's own zips in AC.

## Follow-ups

- `acdata::racing_line_points` and the Blender intermediate's `racing_line::sample` (#452) compute the same points; have the intermediate call `racing_line_points` so `ideal_line.ai` and the Blender arrays cannot drift (review of #453).

- **T-193 fix after Matt's first AC drive (17 Dec):** timing did not run in practice and the track did not load in Time Attack. A point-to-point export now puts the pit boxes on the grid slots, behind the start gate (practice spawns in a box), and writes `ai/pit_lane.ai` from the racing line over the grid (`scene::grid_pits`, `scene::ab_pit_path`). Needs a recheck in AC: practice, hotlap and race timing, and Time Attack loading. `ideal_line.ai` is still missing.

- A supervised drive in AC (Matt's PC): the A-to-B timer starts and stops, the cars
  spawn on the grid, the AI drives to the finish.
- Drag the finish line on the map, as the start line can be (it sits where a car at
  full speed can stop before the road's end for now).
- A barrier at a point-to-point road's ends (the land's boundary wall is the only one).
- Leftover wrapping in `max_heading_change`, `total_turning` and `ground/clearance.rs`
  (harmless on an open road today).
- Pit lanes and roads that cross themselves (overpasses) on point-to-point tracks.
- Sectors on point-to-point tracks (cleared for now) and the CLI's lap and "longest
  straight" wording for open roads.

## Checkpoint (19 Dec): hotlap challenge crash, second cause (T-193)

- Practice on the 19 Dec hillclimb export loads and times. Hotlap challenge crashed at acs.exe +0x1bba0b (read at index -1), the same spot as the 17 Dec whole-road ideal line, right after "Initialize straights for 'ideal_line'". AC's `log.txt` is overwritten by the next launch; the failed run's copy is in `crash_report_*.zip` beside it.
- Cause (hypothesis, from comparing with the Aurelia files that loaded): our ideal line began 0.14 m behind checkpoint 0; loading files begin just past it. Fix: `ideal_stretch` starts at the first point at or past the gate. Retest zip: `ac-test-2026-12-19/hillclimb_ac_v2.zip`.
- **Confirmed (19 Dec, Matt): hotlap challenge on the v2 hillclimb export works.**
- Still open: `ui_track.json` has no "rally" tag; A-to-B live timer unconfirmed.

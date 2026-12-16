# Track layout: point-to-point tracks (T-071)

**Done when:** A layout marked Point-to-point in the Track card exports as an A-to-B track (AC_AB_START and AC_AB_FINISH gates, no AC_TIME lap gate, an open AI line) that passes stb-validate; CI exports and validates a point-to-point fixture.

**Status:** in progress

## What exists now

- **Model (1/4):** `Document::is_point_to_point` / `set_point_to_point` and
  `Editor::set_point_to_point` (one undo step) in `editor/point_to_point.rs`, saved as
  `pointToPoint`. The layout stays open; Auto-close does nothing. `Centreline::open`
  (`track/centreline/open.rs`) is an open road; `Layout::open_centreline`
  (`layout/open_road.rs`) gives the layout from its start to its end.

## Follow-ups

- None yet.

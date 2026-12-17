# Walls and barriers: snapping and boundary wall (T-153, T-091, T-176)

**Done when:** A wall end follows only the road it started on, walls stand clear of kerbs, and every export has a wall round the edge of the land.

**Status:** merged (PRs 1/2 to 3/3 on main)

## What exists now

- A wall end follows the pointer only along the road it is on (T-153): `Layout::position_near` searches a window round the end's current distance (wrapping over a circuit's start line). A drag moves at most 300 m a step; a new wall's second click must land within 1,500 m of its first (`session/wall_edit.rs`, `DRAG_REACH_M`, `ADD_REACH_M`).
- A wall stands past any kerb beside it (T-176): `wall_sections` takes a `clear_m(s)` and uses `max(gap, kerb width)`, in the export, the map and the 3D preview.
- Every export with land has a boundary wall (T-091): four concrete walls, 6 m high, round the land's bounding box, standing on the built ground and named like other walls (`NNWALLn`). `scene/boundary.rs`, added in `editor/land_export.rs` after the user's walls.

## Follow-ups

- No switch to turn the boundary wall off or change its height or kind yet; the 3D preview does not draw it.
- The map does not yet show which road a dragged end follows.
- Supervised check in Formula Libre that the boundary wall stops a car.

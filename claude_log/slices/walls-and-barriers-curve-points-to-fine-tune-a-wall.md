# Walls and barriers: curve points to fine-tune a wall (T-022)

**Done when:** a wall can have curve points that set its distance from the road edge at chosen places, edited on the map, saved, undone and exported

**Status:** in progress (PR 1: wall curve points)

## What exists now

A wall has optional `points` (saved under the wall as `points: [{station, offsetM}]`): each sets the wall's gap from the road edge at a station. The wall keeps its own gap at both ends; `wall::OffsetCurve` (a monotone cubic, so no overshoot) runs through the points. `wall::wall_fit` gives the stretch plus the gap curve; `wall_sections` and the fold check use it. Edits are in `editor/wall_point.rs` (add, move, place, set gap, remove; a drag is one undo step). The Godot bridge is `session/wall_point.rs` and `wall_api.rs` (`add_wall_point_at`, `remove_wall_point`, handle ids `w1/p0`, `curve_points` in each wall view). On the map: Edit walls, select a wall, Add curve point, click the wall; drag a diamond along and out from the road; right-click removes it. Points limit: 32 per wall, 2 m apart and from the ends.

## Follow-ups

- Free-placed walls (not tied to the road edge), road edge curve points, tree bands beside a pulled-out wall use the widest gap (`Wall::widest_offset_m`).

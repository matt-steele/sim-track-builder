# Walls and barriers: walls placed by map points (T-278 T-279)

**Done when:** a wall can be drawn on the map by clicking points anywhere (not tied to the road edge), edited, saved, undone and exported

**Status:** merged (PR to be numbered by the reviewer; one PR, one commit per step)

## What exists now

A wall can be drawn by map points, anywhere, not tied to the road edge (T-278). `wall::FreeWall` holds `points` (world x/z, like a structure's centre), a kind and a height; `check_line` limits it to 2 to 64 points, at least 1 m apart. `FreeWall::sections` gives the cross-sections (centred on the line, corners averaged) that `editor/wall_export.rs` adds after the road walls, for both the export and the 3D preview. Saved as `freeWalls`; edits in `editor/free_wall.rs` (document) and `free_wall_state.rs` (undo steps, a point or height drag merged). Road edits, reversing and element removal never touch it.

In the app the map walls join the Walls card's list (`WallView.free`, `session/free_wall.rs`): the same wall calls dispatch by id. Handles are `f1/start`, `f1/end` and `f1/p2`. The card's "Draw wall on the map" button takes a click per point and "Finish wall" adds it (`TrackSession.add_free_wall`); the inspector hides side and gap for it. T-279: a road wall's base height is read at `LayoutSample::edge_m(side)`, so a trimmed edge is followed.

## Follow-ups

- The Godot unit tests for the new panel, view and inspector paths were written without a local Godot; the CI `godot` gate is the first run of them.
- Free walls are not in the Blender intermediate JSON (needs schema 0.1.5); the kn5 carries them.
- A point cannot be dragged onto the road to snap to its edge; a closed (looped) free wall is not offered.

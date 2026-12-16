# Walls and barriers: boundary wall hidden by a falling edge (T-217)

**Done when:** Every export's land runs 60 m past the boundary wall and falls at least the wall's height by its edge, and the wall is collision-only, so the player never sees it.

**Status:** in review (PR stack)

## What exists now

- **Map edge standard (T-217, Matt's note 1):** the land runs on past the boundary wall for a 60 m skirt (`LAND_SKIRT_M`) that sinks smoothly by 8 m (`LAND_SKIRT_DROP_M`, the wall's 6 m plus 2 m). `ground/land/edge.rs` works out the fall; `grid_row` subtracts it from the grid points past the playable box (the seams' box plus the 100 m margin). `LandSpec` has `skirt_m` and `skirt_drop_m` (zero means a level edge).
- **The boundary wall is collision only:** `WallBuild.hidden` writes its meshes with `visible = false` (they keep the `WALL` name, so they still stop a car). `boundary_walls` stands it on the playable box (land box less the skirt). The 3D preview no longer draws it (`Editor::boundary_builds` removed).
- Still saved nowhere: the standard has no switch; the wall's on/off detail (`no_boundary_wall`) is unchanged.

## Follow-ups

- Supervised check in Formula Libre and AC that a hidden `WALL` mesh still collides and that the edge reads as the world falling away.
- If Formula Libre ignores invisible collision meshes, make the wall visible again with `hidden: false` in `scene/boundary.rs` (the land's skirt still hides most of it).

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.

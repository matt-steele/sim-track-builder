# 3D preview: ground edits only through saved terrain points (T-181)

**Done when:** clicking bare ground in the 3D preview never moves unsaved ground: the old height handle and its Rust code are gone and terrain points are the only way to reshape the ground

**Status:** in progress (T-181 only; T-177 and T-182 are separate slices)

## What exists now

- The 3D preview's ground is reshaped only through the Land terrain card's terrain
  points (saved, undoable). The T-054 spike's height handle is gone: no `height_handle.gd`,
  no `pick`, `grab`, `place`, `drag_to`, `end_drag`, `has_handle` or `handle_position` on
  `TerrainPreview` / `TerrainSession`, and `refit` no longer has a "fit now" mode.
- With no tool open, a left drag in the 3D view pans and a plain click does nothing.
  `TerrainPreview.ground_hit` and `ground_height` stay for the terrain-point tool.

## Follow-ups

- `stb_core::terrain::brush` is now used only by test fixtures (it builds bumps); it can be deleted once those tests build their bumps another way.
- The Godot unit tests were edited without a local Godot; CI is the first run of them.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.

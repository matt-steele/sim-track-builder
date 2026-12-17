# Kerbs: editable profile, ribs and colours (T-232, T-233, T-234)

**Done when:** a kerb's cross-section profile, optional ribs (height, width, spacing) and repeating colours with band length can be edited in the Kerbs inspector and show identically in the 3D preview and the AC export

**Status:** merged (PRs #342, #343, #349, #354)

## What exists now

- A kerb's save (`kerbs`) has optional `profilePoints` (up to 12 points of `t` across and `rise` as a share of height; both edges stay flush), `ribs` (`heightM`, `widthM`, `spacingM`) and `colours` (`colours` as `[r,g,b]` lists of 2 to 4, `bandM`). Code: `stb-core::kerb::{look, ribs, colours}`; presets are starting points (`KerbProfile::points`).
- Mesh: `scene/kerb.rs` puts a column at each profile point; `scene/kerb/ribs.rs` builds ribs as small blocks on the surface. Colours use one shared `kerb.dds` with a slot per pattern (`texture::kerb_atlas`, `export::kerb_texture_for`, `KerbShape::uv`); the preview reads the same texture from `TerrainPreview.kerb_texture`.
- App: the Kerbs inspector has a profile editor (`ui/kerb_profile_editor.gd`: drag, click to add, right-click to remove), a Ribbed box with height, width and spacing, and colour buttons with add, remove, a band length and a red-and-white reset.
- Choices: `decisions/kerbs.md`.

## Follow-ups

- Supervised drive in Assetto Corsa and Formula Libre still to do (Matt's AC test window): ribs, custom profile and colour atlas.
- Mesh columns are the union of every kerb's profile points on a side; consider a cap or per-run columns.
- `KerbProfile::rise` and `slope` are now unused outside tests (Custom returns 0); remove them.
- The first rib starts inside the width taper and can leave a sliver; start ribs after `TAPER_M`. `flush` could push an empty mesh if one block exceeds the vertex limit, and long kerbs have no rib vertex budget.
- Quads between rows of different colour patterns interpolate `u` across slots; duplicating a row at the change would fix it.
- `ColorPickerButton.color_changed` fires continuously while dragging; undo is already one step (shared merge key `kerb-colours`), but applying on popup close would cut the work.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.

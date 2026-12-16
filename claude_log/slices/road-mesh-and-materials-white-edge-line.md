# Road mesh and materials: white edge line (T-231)

**Done when:** a track exports and previews a 5 inch white edge line on both sides of the racing surface, with a per-track toggle on by default

**Status:** in progress (stack of 3: core paint, saved toggle and export, preview and app toggle)

## What exists now

- Reference photo: project file `reference/white-edge-line.jpeg` (a grainy white line along the road edge, between the asphalt and the kerb).
- 1/3: `scene/edge_line.rs` builds white quads 127 mm wide just inside each road edge (the road keeps its full width; kerbs lie outside it). `SceneSpec::edge_lines` (off by default at this level) adds them to the white paint, exported as visual-only `MARKS<n>` meshes. White paint is now a grainy texture (`scene/paint.rs`), and paint UVs count repeats of `PAINT_TILE_M` (0.5 m) so grain keeps its size on a thin line.

## Follow-ups

- 2/3 and 3/3 still to do: the saved per-track toggle (on by default) and export wiring; the 3D preview and the toggle in the app.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.

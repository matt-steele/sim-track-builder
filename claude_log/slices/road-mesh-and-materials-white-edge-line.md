# Road mesh and materials: white edge line (T-231)

**Done when:** a track exports and previews a 5 inch white edge line on both sides of the racing surface, with a per-track toggle on by default

**Status:** merged (PRs #331, #333, #334); the look in AC is queued with the other look checks

## What exists now

- Reference photo: project file `reference/white-edge-line.jpeg` (a grainy white line along the road edge, between the asphalt and the kerb).
- 3/3: the 3D preview draws the same quads in the pit paint's white (`TerrainSession::set_edge_lines`, `pit_paint_arrays`), and the Track card has a "White edge line" switch (`layout_panel.gd`, `TrackSession.edge_lines` and `set_edge_lines`).
- 2/3: `editor/edge_lines.rs`: `Document::edge_lines` (default on), saved as `edgeLines` only when off, `with_edge_lines` puts it in the export spec, `Editor::set_edge_lines` is one undo step and rebuilds no layout. Every editor export now has the white paint's texture and material when on.
- 1/3: `scene/edge_line.rs` builds white quads 127 mm wide just inside each road edge (the road keeps its full width; kerbs lie outside it). `SceneSpec::edge_lines` (off by default at this level) adds them to the white paint, exported as visual-only `MARKS<n>` meshes. White paint is now a grainy texture (`scene/paint.rs`), and paint UVs count repeats of `PAINT_TILE_M` (0.5 m) so grain keeps its size on a thin line.

## Follow-ups

- From the reviews, not blocking: the line runs straight across the pit entry and exit mouths, where real circuits often break it; each quad restarts its grain at UV 0.
- A supervised look in AC at the line (width, grain, kerb meeting) is queued with the other look checks.
- Cosmetic, from #328's review: the pavement seam grid does not wrap at the lap length, so the spacing at the start line can be short.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.

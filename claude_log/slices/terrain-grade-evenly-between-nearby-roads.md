# Terrain: grade evenly between nearby roads (T-164)

**Done when:** on Laguna Seca the ground between road edges up to 50 m apart grades evenly from one edge to the other with no dip, in the 3D preview and the AC export (ground-gaps passes), and the falloff is adjustable in the Land terrain card with defaults that improve existing tracks without edits

**Status:** in progress

## What exists now

- `stb-core::terrain::fill`: the gap fill inside `BlendAccumulator` (gap width from 8
  compass directions, straight grade across gaps up to `BlendSpec::gap_fill_m`). Used by
  the preview (`terrain::conform`, now node by node over `conform/index.rs`) and the
  export's land (`ground::land::seams`). On Laguna Seca the worst trough between road
  edges under 50 m apart went from 7.4 m to 0.2 m; the export passes `ground-gaps`.
- Per-track falloff settings: `ground::LandBlend` (width, steepest bank, widest graded
  gap), saved as `landBlend` by `editor::land_blend` (undoable `Editor::set_land_blend`),
  applied by `LandBlend::land` (export, `editor/land_export.rs`) and `LandBlend::conform`
  (3D preview, `TerrainSession::set_land_blend`). Godot: `land_blend`,
  `set_land_blend`, `land_blend_limits` on `TrackSession`; the Land terrain card's
  Falloff section (`godot/ui/terrain_panel.gd`).

## Follow-ups

- Where a sharp corner's two sides open out, the graded ground ends in a short fade
  (about an embankment's 0.6 grade), and the very inside of some corners shows a small
  kink in the relief. A smoother shape would need a membrane-style solve.
- The preview's conform step is about 50% slower on Laguna Seca (0.2 s to 0.3 s); it now
  works node by node, so it can be split across threads (for the edit-performance work).

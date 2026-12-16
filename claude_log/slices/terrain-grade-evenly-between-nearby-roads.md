# Terrain: grade evenly between nearby roads (T-164)

**Done when:** on Laguna Seca the ground between road edges up to 50 m apart grades evenly from one edge to the other with no dip, in the 3D preview and the AC export (ground-gaps passes), and the falloff is adjustable in the Land terrain card with defaults that improve existing tracks without edits

**Status:** merged (PRs #211, #212, #213, #221)

## What exists now

- `stb-core::terrain::fill`: the gap fill inside `BlendAccumulator` (gap width from 8
  compass directions, straight grade across gaps up to `BlendSpec::gap_fill_m`). Used by
  the preview (`terrain::conform`, node by node over `conform/index.rs`, the fill seeing
  the road as 8 m chords from `conform/road.rs`) and the
  export's land (`ground::land::seams`). On Laguna Seca the worst trough between road
  edges under 50 m apart went from 7.4 m to 0.2 m; the export passes `ground-gaps`.
- Per-track falloff settings: `ground::LandBlend` (width, steepest bank, widest graded
  gap), saved as `landBlend` by `editor::land_blend` (undoable `Editor::set_land_blend`),
  applied by `LandBlend::land` (export, `editor/land_export.rs`) and `LandBlend::conform`
  (3D preview, `TerrainSession::set_land_blend`). Godot: `land_blend`,
  `set_land_blend`, `land_blend_limits` on `TrackSession`; the Land terrain card's
  Falloff section (`godot/ui/terrain_panel.gd`).
- Land terrain points in the 3D preview (T-178): `godot/ui/preview3d/land_markers.gd`
  draws a pin per point (picked by `pin_at`), and `preview_view.gd`'s terrain mode adds
  and picks points through the Land terrain card, never dropping the old ground handle.
  `TerrainPreview.ground_hit` and `ground_height` (`terrain_session/ground.rs`) find the
  ground under a click without moving anything.

## Follow-ups

- Where a sharp corner's two sides open out, the graded ground ends in a short fade
  (about an embankment's 0.6 grade), and the very inside of some corners shows a small
  kink in the relief. A smoother shape would need a membrane-style solve.
- The preview's conform step is about 50% slower on Laguna Seca (0.2 s to 0.3 s) and
  about four times slower on a dense 27 km serpentine (0.11 s to 0.48 s, with the fill
  seeing 8 m chords, `conform/road.rs`); it works node by node, so it can be split
  across threads (for the edit-performance work).
- The preview grades only between stretches of the main road; the export also grades
  between the road, pit lanes and drivable areas. Feeding those to the preview's
  conform step would make the two match.
- The old T-054 ground handle in the 3D preview still sculpts ground that is neither
  saved nor undoable when no tool is editing; it should be retired or turned into
  undoable terrain points.

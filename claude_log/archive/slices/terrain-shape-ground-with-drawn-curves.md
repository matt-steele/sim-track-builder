# Terrain: shape ground with drawn curves (T-180)

**Done when:** a terrain curve drawn on the map (add, move, remove points, each with its own height) raises or lowers the land along it with its own top width and falloff, undoes cleanly, shows in the 3D preview, and a CI fixture with curves exports with ground-gaps and stb-validate passing

**Status:** merged (PRs #267, #268, #269)

## What exists now

- `stb-core::ground::terrain_curve` (`TerrainCurve`, `CurvePoint`, limits, `check_curves`)
  and `ground::curve_shape` (`CurveShape`: the sampled line, eased heights, boxes for
  skipping far segments, `bump_at`). `Landform::with_curves` adds every curve to the
  land, so the export (`editor/land_export.rs`) and anything else reading the land see
  them.
- Saved as `terrainCurves` (`editor/terrain_curves.rs`); undoable edits in
  `editor/terrain_curve_state.rs` (start, insert, move, raise, remove a point, set the
  flat top and falloff, remove a curve).
- CI exports and validates `terrain-curve-circuit.stbtrack` (`scripts/validate-exports.sh`
  and `stb-validate/tests/golden_terrain_curves.rs`).
- Session and bridge: `stb-godot/src/session/land_curve.rs` (`LandCurveView`, picking a
  point or a place on a line, the edits) and `land_curve_api.rs`. The 3D preview's
  natural ground takes the curves (`TerrainSession::set_land(points, curves)`).
- App: the Land terrain card's Terrain curves section (`godot/ui/terrain_curves.gd`: Draw
  curve, the list, the selection), the map layer `godot/ui/curve_view.gd` (between
  `terrain_view.gd` and `wall_view.gd` in the view chain) and the inspector card
  `godot/ui/curve_inspector.gd`. `main.gd` routes the view's signals and picks
  (`pick_terrain_curve`); Delete removes the selected curve point.

## Follow-ups

- The 3D preview shows the shaped ground but no curve markers; drawing and dragging
  curve points there (as terrain points can be) would need pins along the line.
- The map's fit ignores curves, so a curve drawn far outside the track can be off screen
  after F (fit).
- The old T-054 ground handle in the 3D preview still sculpts unsaved ground.

# Terrain: shape ground with drawn curves (T-TBD)

**Done when:** a terrain curve drawn on the map (add, move, remove points, each with its own height) raises or lowers the land along it with its own top width and falloff, undoes cleanly, shows in the 3D preview, and a CI fixture with curves exports with ground-gaps and stb-validate passing

**Status:** in progress (PR 1/3: core model, edits and export)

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

## Follow-ups

- None yet.

# Terrain: procedural terrain (T-042)

**Done when:** turning on generated relief in the Land terrain card (seed, height, feature size, roughness) shapes rolling land around the track that meets the road, undoes cleanly, is saved in the .stbtrack, shows the same in the 3D preview, and a CI fixture with relief exports under the 5 km time gate with stb-validate and ground-gaps passing

**Status:** in progress

## What exists now

- `stb-core::ground::relief`: `Relief` (seed, height, hill size, roughness, with limits
  and `check`) and its seeded fractal gradient noise (`relief/noise.rs`, our own, so a
  save rebuilds the same hills everywhere). `Landform::with_relief` adds it to the
  natural ground, so the export's land (`editor/land_export.rs`) takes it.
- Saved as `terrainRelief` (`editor/terrain_relief.rs`, absent when off); undoable
  `Editor::set_relief` (on and off are steps of their own, a slider drag is one step).
- CI exports and validates `relief-circuit.stbtrack` (`scripts/validate-exports.sh`,
  `stb-validate/tests/golden_relief.rs`).

## Follow-ups

- GeoTIFF elevation import is the next slice (T-058); it can add a sampled grid to the
  same `Landform`.

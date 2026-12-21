# Terrain: procedural terrain (T-042)

**Done when:** turning on generated relief in the Land terrain card (seed, height, feature size, roughness) shapes rolling land around the track that meets the road, undoes cleanly, is saved in the .stbtrack, shows the same in the 3D preview, and a CI fixture with relief exports under the 5 km time gate with stb-validate and ground-gaps passing

**Status:** merged (PRs #280, #281, #282)

## What exists now

- `stb-core::ground::relief`: `Relief` (seed, height, hill size, roughness, with limits
  and `check`) and its seeded fractal gradient noise (`relief/noise.rs`, our own, so a
  save rebuilds the same hills everywhere). `Landform::with_relief` adds it to the
  natural ground, so the export's land (`editor/land_export.rs`) takes it.
- Saved as `terrainRelief` (`editor/terrain_relief.rs`, absent when off); undoable
  `Editor::set_relief` (on and off are steps of their own, a slider drag is one step).
- 3D preview and bridge: `TerrainSession::set_relief` (`terrain_session/land.rs`)
  rebuilds the preview's natural ground with it; `Session::relief` / `set_relief`;
  `TrackSession.relief_limits()` (with the defaults), `relief()` and `set_relief()` in
  `stb-godot/src/relief_api.rs`.
- App: the Land terrain card's "Generated hills" section (`godot/ui/terrain_relief.gd`,
  between the terrain curves and the falloff): a Rolling hills switch, a seed with
  New seed, height, hill size and roughness. Picture: project file
  `procedural-terrain/laguna-hills-off-on.png`.
- CI exports and validates `relief-circuit.stbtrack` (`scripts/validate-exports.sh`,
  `stb-validate/tests/golden_relief.rs`).

## Follow-ups

- When terrain points and relief change in one refresh, the preview rebuilds its
  natural grid twice (`set_land`, then `set_relief`); a combined setter would halve it.
- GeoTIFF elevation import is the next slice (T-058); it can add a sampled grid to the
  same `Landform`.

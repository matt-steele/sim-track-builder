# Export: Godot runtime loads Terrain3D terrain (STBG-12)

**Done when:** A .stbg track loads with its terrain (height, material, colour and hole maps) in Godot 4.8: a Terrain3D node when the extension is loaded, otherwise a collision-only heightmap body; CI loads a terrain fixture on the pinned 4.8 build and checks the heightmap fallback (the Terrain3D node is built when present but not yet tested in CI, see follow-ups); every new function has a unit test (STBG-12)

**Status:** merged (PR #524)

## What exists now

- `loader/terrain_maps.gd` (engine-free): Terrain3D control words (base, overlay, blend, hole bits) from the material and hole maps, and height checks.
- `features/terrain_feature.gd`: reads the manifest `terrain` maps (size checked against the grid, slots checked against the class list), builds a `Terrain` node under the track root placed from the f64 origin. Stats gain `terrain` (sample count).
- `adapter/engine_adapter.gd`: `make_terrain3d` (only when `ClassDB` has `Terrain3D`; imports height, control and colour images at the terrain origin, since Terrain3D ignores its node transform; vertex spacing = cell size) and `make_heightmap_body` (collision-only `HeightMapShape3D` stand-in).
- Tests: `test_terrain_maps.gd`, `test_terrain_feature.gd`; the runtime CI job now loads a `terrain_0.2.0.stbg` fixture (`with_terrain` in the fixture builder) and compares the sample count.
- Decision: Terrain3D is optional at runtime (`claude_log/decisions/export-godot-runtime-loads-terrain3d-terrain.md`).

## Follow-ups

- The Terrain3D node path is untested in CI: the release binary could not be fetched or hash-pinned from the build session. Add a `TERRAIN3D_*` pin in `scripts/godot/pins.env`, fetch it into the runtime job, and assert mode `terrain3d` for the fixture.
- Hole map and overlay blend are encoded in the control words; verify their look in Terrain3D once the pin lands.
- Terrain materials are not applied yet (slots only); texture assets per class follow with STBG-17.

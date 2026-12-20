# Export: Godot runtime loads vegetation instances (STBG-16)

**Done when:** Rocks, bushes and trees load from the .stbg instance buffers with up to 4 LODs, lower LODs casting shadows, through Terrain3D's instancer when it offers every call used and as multimesh nodes otherwise; CI checks the multimesh path and the guard that declines an incomplete Terrain3D; every new function has a unit test (STBG-16)

**Status:** merged (PR #545)

## What exists now

- `loader/instance_lods.gd` (engine-free): `plan` keeps at most four of an instance set's `mesh_lods` and gives each level's switch distance (the manifest's, from the best mesh's `lod_group`, else 60 m steps); every level casts shadows, so far trees still shadow the ground. `to_transforms` turns a buffer into world-space `Transform3D`s.
- `adapter/engine_adapter.gd`: `add_instances_to_terrain3d` builds a `Terrain3DMeshAsset` (one scene, nodes `<species>_LOD<n>`, `last_lod`, `last_shadow_lod`, LOD ranges) and plants the transforms through the terrain's instancer; `make_multimesh_node` is the fallback node.
- `features/instance_feature.gd`: runs after the terrain; uses the instancer when the terrain is Terrain3D, otherwise one multimesh node per LOD with visibility ranges and shadows. `terrain_feature.gd` now returns its `node`.
- CI: the `instances_<version>.stbg` fixture has two LODs; unit tests cover the plan, the fallback and the declining adapter.

## Follow-ups

- Run the Terrain3D path in CI when the extension is pinned; until then CI proves the fallback and the guard (`terrain3d_instancing_ok`), which declines a Terrain3D missing any method or property used. New assets take the next free id (`get_mesh_count`).
- The fallback multimesh covers a whole chunk, and visibility range is measured to the node's bounds, so LODs switch per chunk, not per tree (lesson from #526). Split big sets into tiles if that shows.
- The Terrain3D property and method names (`set_mesh_asset`, `add_transforms`, `lodN_range`, `last_shadow_lod`) are written from its documentation and are not run in CI, since the extension is not pinned yet (see the Terrain3D decision). Check them when the pin lands.
- Impostors (`impostor` texture) are still unused.

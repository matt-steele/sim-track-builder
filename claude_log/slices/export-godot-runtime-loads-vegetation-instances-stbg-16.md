# Export: Godot runtime loads vegetation instances (STBG-16) (STBG-16)

**Done when:** Rocks, bushes and trees load through Terrain3D's instancer from the .stbg instance buffers (4 LODs max, lower LODs cast shadows), checked in CI; every new function has a unit test (STBG-16)

**Status:** merged (this PR, one PR slice)

## What exists now

- `loader/instance_lods.gd` (engine-free): `plan` keeps at most four of an instance set's `mesh_lods` and gives each level's switch distance (the manifest's, from the best mesh's `lod_group`, else 60 m steps); every level casts shadows, so far trees still shadow the ground. `to_transforms` turns a buffer into world-space `Transform3D`s.
- `adapter/engine_adapter.gd`: `add_instances_to_terrain3d` builds a `Terrain3DMeshAsset` (one scene, nodes `<species>_LOD<n>`, `last_lod`, `last_shadow_lod`, LOD ranges) and plants the transforms through the terrain's instancer; `make_multimesh_node` is the fallback node.
- `features/instance_feature.gd`: runs after the terrain; uses the instancer when the terrain is Terrain3D, otherwise one multimesh node per LOD with visibility ranges and shadows. `terrain_feature.gd` now returns its `node`.
- CI: the `instances_<version>.stbg` fixture has two LODs; unit tests cover the plan, the fallback and the declining adapter.

## Follow-ups

- The Terrain3D property and method names (`set_mesh_asset`, `add_transforms`, `lodN_range`, `last_shadow_lod`) are written from its documentation and are not run in CI, since the extension is not pinned yet (see the Terrain3D decision). Check them when the pin lands.
- Impostors (`impostor` texture) are still unused.

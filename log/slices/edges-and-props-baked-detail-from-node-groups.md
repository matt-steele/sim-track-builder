# Edges and props: baked detail from node groups

**Done when:** on Cholla the kerb, concrete, steel and tyre materials ship a txNormal baked in CI from high-resolution node-group geometry (with the pack's grain kept), editor kerb colours unchanged, and the output checks and budgets pass

**Tickets:** T-120.

**Stack:** one PR (1/1).

## What changed

- `stb_plus.build.edge_detail` (no bpy): `RELIEF_CONTRACT` (the `STB Edge Relief` group's inputs: name, type, range, default), `load_edge_detail` (`assets/library/edge_detail.json`: relief values per edge material, the bake's reach; refused with every problem), `contract_differences`.
- `blender/edge_relief.py`: `relief_group()` builds the Geometry Nodes group to the contract (subdivide; seams, flutes and torus noise from the UVs, repeating per tile; move along the normal). `relief_tile` makes a flat low tile and its high twin through the group in `STB edge relief tiles`, 10 km below the track. `add_relief_tiles` tags each used material's low tile (`bake_stage.tag_low`) at its pack normal map's side; the high tile draws with the pack material, so the pack's grain bakes in.
- `blender/edges.add_edges` adds the tiles after the edge objects; the existing bake step bakes them and `steps._compose` puts each map in its kn5 material's `txNormal`. No `steps.py` change.
- `edges.uv_normal_map`: edge materials in the `.blend` read the pack normal map without the green flip (it lit them upside down; decision).
- Cholla (local, no ingest artefact): report passes, `bake.normalsInKn5` = kerb, concrete, steel, tyres; the four tile bakes take about 16 s; kn5 163.4 MB (same as before: the maps replace the pack's, same sides).

## Status

PR open; nothing left in this slice once it merges.

## Next (the next T-120 slice)

1. Shipped kerb and barrier meshes from node groups on the source collection's kerb and wall curves, keeping the physics fit checks; then remove the Python generators (T-120's done-when).
2. Props as library instances with high-to-low baked models (T-124 board group, T-101 rows); run-off (T-88 infield service road, T-87 spur sink); fence flicker recipe as a library asset.
3. Scatter's preview material flips the normal map's green the same wrong way (`edges.normal_map`); for the vegetation slice.
4. Move `STB Edge Relief` into the versioned node-group library once T-117 PR 4 makes it.

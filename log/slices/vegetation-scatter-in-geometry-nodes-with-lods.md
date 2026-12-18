# Vegetation: scatter in Geometry Nodes with LODs

**Done when:** scatter is placed once on the final terrain, driven by its masks, drawn in the .blend by a Geometry Nodes group the kn5 is read back from, with far LOD cards and baked card normals, inside every preset's budgets on Cholla and Larkspur

**Tickets:** T-118, T-127.

**Stack:** three PRs, each on the one before. PR 1 merged (#142).

1. Scatter placed once on the final ground; far LOD cards for trees; tree draw distances (T-127).
2. The scatter in the `.blend` as a Geometry Nodes group, the kn5 read back from it.
3. Foliage cards get normal maps baked from high-resolution sources (the bake stage's tags).

## Shared files

PR 1: `build/plan.py`, `build/choices.py`, `build/dressing.py`, `build/scatter_terrain.py` (placement once), `build/kn5_scatter.py` (lodIn), `blender/scatter.py`, `presets/presets.json` (tree rows).

## What changed

PR 1:

- `scatter/run.py`: `regional_scatter(..., deferred=True)` chooses the pack and keeps the site without placing; `placed()` places later. `prepare(..., place_scatter=False)`, and `planned` places once at the end (on the terrain when there is one; never when scatter is skipped). `prepare` alone still places at once.
- `scatter/lods.py`: `far_card(shape)`, the two upright planes of a card closest to a right angle (the near card's own vertices and triangles). A rule's `farLodOutM` adds kind `<kind>_lod1` meshes (`far_meshes`) drawn from `lodOutM` to `farLodOutM`; `ScatterMesh.lod_in_m` reaches the kn5's `lodIn`.
- Packs: trees `lodOutM` 500, `farLodOutM` 1200; temperate tree chunks 150 m (were 300). Presets: `polish_scatter_tree` 200/300/450 m, `polish_scatter_tree_lod1` from there to 600/1000/1500 m.
- `.blend`: far cards are created but hidden (they repeat planes of the near cards).

PR 2:

- `scatter/nodes.py`: the `STB Scatter Instances` contract (Geometry, Models, Density 0-1, Scale 0.1-4), point attribute names, `keep_numbers`, `ReadMesh` and `scene_mesh` (within 1 mm the plan's mesh is kept to the bit). `ScatterMesh.layout` carries each instance's position, turn, scale and variant; `ScatterBuild.shapes(kind)` gives a kind's models (far cards for `_lod1`).
- `blender/scatter_nodes.py`: the group built to the contract (drop points by `stb_keep >= Density`, Instance on Points picking `stb_variant` from the Models collection, turn, scale, Realize); `group_inputs` for the contract check; `set_input` (Blender 5.2 sets modifier inputs through `modifier.properties.inputs`).
- `blender/scatter.py`: point clouds with the group; models per kind in `STB scatter models <kind>`, 10 km below, free normals on the points; pack normal maps read without the green flip (`edges.uv_normal_map`, #141).
- `blender/scatter_read.py` (hidden objects and switched-off groups are read as shown; the object's transform counts) and one step in `blender/steps.py` (`scatter_read`, before compose, left out with scatter): the kn5 scatter is read back from the scene.
- #142 review follow-ups: far-card planes grouped by geometry (separate back-face vertices kept, degenerate triangles skipped, one-sided planar shapes are not cards); every pack far group must be in every preset (test); desert tree chunks 150 m; the planned test checks the scatter stands on the terrain.

## Status

- PR 1, Larkspur low (Blender build passes, 264 s; main 293 s): placement identical to main (14,305 trees, 6,755 understory, 19,943 grass). Over 211 cameras along the lap, mean tree triangles in view 186k on main, 134k now (max 229k to 185k); draw calls in view mean 456 to 467. Worst-view budget: 1.37M of 1.5M triangles, 746 of 1,000 draw calls (the worst view counts near and far cards together).
- PR 2, Cholla with its ingest artefact, high, with bake: build passes in 400 s, 1.02M triangles, 687 draw calls (desert tree chunks now 150 m: +10).
- PR 2, Larkspur low without bake: build passes in 174 s; every scatter node of the kn5 is byte-identical to `stb-plus export` (the read-back keeps the plan's meshes). The terrain meshes' last tangent component differs by about 1e-12 between the two paths; not scatter's, and not looked into here.
- PR 1, Cholla with its ingest artefact (`stb-plus export`, low and high): passes; 1.02M triangles, 677 draw calls; 521 trees.

## Next

- **Checkpoint for PR 3 (fresh thread, branch on top of #144):**
  1. Desert rock normals: #143 fixed the bake's green flip, but `assets/packs/tier2_scatter_desert/scatter_rock_nm.dds` was made by the old code. Rebuild with `scripts/assets/build_scatter_pack.sh` (downloads Poly Haven scans; dl.polyhaven.org is allowed), only the rock recipe (copy the pack keeping the rock recipe, as the temperate tree slice did, so other textures stay byte-identical); check whether the temperate rock map came from the same code and rebuild it too if so.
  2. Card normals from high-res sources (Matt's standing bake rule): foliage looks go from `ksPerPixelAT` to stock `ksPerPixelAT_NM` (alpha test plus `txNormal`, in `profiles/ac1.json`), with a flat placeholder normal so `bake.with_normals` serves the material. For each card texture, `blender/scatter.py` adds a low "bake sheet" object (one copy of each model of that texture, laid apart; UVs are the atlas cells) tagged with `bake_stage.tag_low` and `stb_material = polish_scatter_<texture>`, and a high twin: the same planes subdivided and displaced along their normal by a height from the atlas alpha (blurred: leaf clumps bulge) plus luminance, through a small Geometry Nodes group built to a contract (pattern: `blender/edge_relief.py`), 10 km below. The bake step then bakes them with no change to bake modules; far cards share the material and so the map. Watch `textureMiB` (a BC1 map per card atlas: tree 2048x4096 is 5.6 MB).
  3. Build Cholla and Larkspur with bake; tick Changes the picture.
- Per-preset scatter density and a drawn-cost-by-distance budget row: T-122.
- Shrub and understory far cards (same `far_card`), once measured worth it.

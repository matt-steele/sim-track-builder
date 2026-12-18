# Vegetation: scatter in Geometry Nodes with LODs

**Done when:** scatter is placed once on the final terrain, driven by its masks, drawn in the .blend by a Geometry Nodes group the kn5 is read back from, with far LOD cards and baked card normals, inside every preset's budgets on Cholla and Larkspur

**Tickets:** T-118, T-127.

**Stack:** three PRs, each on the one before. PR 1 merged (#142), PR 2 merged (#144).

1. Scatter placed once on the final ground; far LOD cards for trees; tree draw distances (T-127).
2. The scatter in the `.blend` as a Geometry Nodes group, the kn5 read back from it.
3. Foliage cards get normal maps rendered from the full plant scans (high-resolution sources).

## Shared files

PR 1: `build/plan.py`, `build/choices.py`, `build/dressing.py`, `build/scatter_terrain.py` (placement once), `build/kn5_scatter.py` (lodIn), `blender/scatter.py`, `presets/presets.json` (tree rows).

PR 3: `scatter/looks.py`, `blender/scatter_assets.py` (`make_card`, `bake_detail`), `blender/scatter_card_normals.py` (new), `scripts/assets/build_scatter_pack.py`, both scatter packs' `pack.json` and new `scatter_*_nm.dds`.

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

PR 3:

- Card normal maps: a card recipe naming a `normal` role renders its views a second time with every scan material showing its camera-frame normal (`blender/scatter_card_normals.py`: the shader's own normal map, alpha cut-outs kept; Raw view, no denoising), and the pack step lays them into a BC1 atlas the size of the colour atlas (`card_normals`: grown past the leaves, unit length). Tangent space against the flat card plane, the build's convention (red +u, green +v, blue out); on the dome-normal cards it adds leaf detail to the dome.
- Looks: `ksPerPixelAT_NM` (alpha test plus `txNormal`); the desert and temperate packs' tree, shrub and grass looks use it with `treeNormal`, `shrubNormal`, `grassNormal`. Far cards share the material and map. The `.blend`'s card materials read the map too.
- Rocks: the committed rock maps are kept (made by #74 with one green flip: the build's convention). `build_scatter_pack.py` no longer flips green again after `bake_detail` (#143 moved the flip there), and fits the bake's power-of-two map to the atlas cell (`fit_square`; `bake_detail` bakes at the power of two at or above the cell).

## Status

- PR 3, Cholla with its ingest artefact, high, with bake: build passes in 366 s; 1.02M triangles, 687 draw calls (as PR 2); texture 115.8 MB on main to 122.7 MB (+7 MB, the three card maps).
- PR 3, Larkspur low with bake: everything passes but the road's marks check ("only 5440 of 6736 hidden marks triangles on the road are painted"); main fails it the same way at low (checked, same numbers), so it is not this slice's. 1.37M of 1.5M triangles, 746 of 1,000 draw calls, 84 of 256 MiB texture.

- PR 1, Larkspur low (Blender build passes, 264 s; main 293 s): placement identical to main (14,305 trees, 6,755 understory, 19,943 grass). Over 211 cameras along the lap, mean tree triangles in view 186k on main, 134k now (max 229k to 185k); draw calls in view mean 456 to 467. Worst-view budget: 1.37M of 1.5M triangles, 746 of 1,000 draw calls (the worst view counts near and far cards together).
- PR 2, Cholla with its ingest artefact, high, with bake: build passes in 400 s, 1.02M triangles, 687 draw calls (desert tree chunks now 150 m: +10).
- PR 2, Larkspur low without bake: build passes in 174 s; every scatter node of the kn5 is byte-identical to `stb-plus export` (the read-back keeps the plan's meshes). The terrain meshes' last tangent component differs by about 1e-12 between the two paths; not scatter's, and not looked into here.
- PR 1, Cholla with its ingest artefact (`stb-plus export`, low and high): passes; 1.02M triangles, 677 draw calls; 521 trees.

## Next

- Per-preset scatter density and a drawn-cost-by-distance budget row: T-122.
- Shrub and understory far cards (same `far_card`), once measured worth it.
- For Matt's AC test window: trees under a low sun; the lit side of each crown should face the sun (the normal maps' green convention is the build's, still unconfirmed in AC).

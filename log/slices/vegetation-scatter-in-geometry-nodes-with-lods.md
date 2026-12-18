# Vegetation: scatter in Geometry Nodes with LODs

**Done when:** scatter is placed once on the final terrain, driven by its masks, drawn in the .blend by a Geometry Nodes group the kn5 is read back from, with far LOD cards and baked card normals, inside every preset's budgets on Cholla and Larkspur

**Tickets:** T-118, T-127.

**Stack:** three PRs, each on the one before.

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

## Status

- PR 1, Larkspur low (Blender build passes, 264 s; main 293 s): placement identical to main (14,305 trees, 6,755 understory, 19,943 grass). Over 211 cameras along the lap, mean tree triangles in view 186k on main, 134k now (max 229k to 185k); draw calls in view mean 456 to 467. Worst-view budget: 1.37M of 1.5M triangles, 746 of 1,000 draw calls (the worst view counts near and far cards together).
- PR 1, Cholla with its ingest artefact (`stb-plus export`, low and high): passes; 1.02M triangles, 677 draw calls; 521 trees.

## Next

- PR 2: switch scatter's `.blend` normal-map preview to `edges.uv_normal_map` once #141 merges (the old green flip lights rocks upside down).
- Per-preset scatter density and a drawn-cost-by-distance budget row: T-122.
- Shrub and understory far cards (same `far_card`), once measured worth it.

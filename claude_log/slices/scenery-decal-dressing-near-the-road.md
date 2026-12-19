# Scenery: decal dressing near the road (TP-151)

**Done when:** the polished export lays flat cut-out pebbles, twigs, flakes and dry tufts on the ground round every stamped rock, plant, prop and barrier (ksPerPixelAT_NM, one atlas and baked normal, fading at the preset's distance), within AC1 stock shaders and the preset budgets

**Status:** in progress (PR open): write "merged" in the slice's last PR, so no docs PR follows the merge

## What exists now

Step 3 of 3 of ground blend (steps 1 and 2: PRs #154 and #156, plan in `blender_plus/log/slices/ground-blended-and-detailed.md`). Once the scatter stamps the ground (`build/ground_stamps.grounded`), the same footprints (plan points where each rock, shrub, tree, prop and barrier meets the ground, by stamp kind) get decals:

- Rules: `scatter.decals` in the scatter pack's `pack.json` (`scatter/decal_rules.py`): atlas grid, per stamp kind the cells it draws, decals per footprint cell, reach, size, lift, slope limit, cap. A look for the atlas role (`ksPerPixelAT_NM`, no shadows) is in `scatter.looks`.
- Placement and meshes: `decals/place.py` (Poisson count per 0.5 m footprint cell, within reach, level open ground, clear of the road), `decals/mesh.py` (a 3 x 3 vertex quad draped on the ground, lifted 1.2 cm, normals from its slope, UVs in an atlas cell, merged per 60 m plan area), `decals/build.py` (`decal_dressing`, returns a `ScatterBuild` of kind `decal` kept in `plan.decals`).
- Atlas: drawn by `decals/atlas.py` and `decals/pieces.py` from the pack's `decalAtlas` recipe (pebbles, twigs, flakes, dry blades), encoded by `scripts/assets/build_decal_atlas.py` (BC3 plus BC1 normal, 1024 px, about 2 MB a pack); desert and temperate packs have one.
- Export: `build/stage_decals.py` writes group `polish_scatter_decal` through the scatter kn5 writer; presets give it 150, 200 and 250 m (low, medium, high) and scale density with `scatterDensity`. The build choice `decals` ("Ground decals") leaves it out. The `.blend` shows the meshes in collection "STB decals" (`blender/decals.py`, display only: the kn5 is written from the plan).

## Follow-ups

- AC test window (Matt's PC): decals at chase distance sit clean (no z-fight or flicker, soft cut-out edges), fade by 150 to 250 m without popping, no visible tile.
- The litter bake in Blender could replace the numpy atlas for richer pieces; same pack format.
- Decals could also draw from the cliff and scree masks (#155) and follow the road-edge sediment later.

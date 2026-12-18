# Bake pipeline: shader graphs to stock-shader texture sets

**Done when:** road and terrain materials are authored as node graphs and baked to the stock AC1 shaders' texture slots, with high-resolution geometry baked to normal maps, tolerance-compared in CI

**Tickets:** T-117.

**Stack:** not opened yet.

## What changed

## Status

## Next

## What exists (PR 1 of 3)

- `stb_plus.bake` (no bpy): `STOCK_SLOTS` (road `ksPerPixelMultiMap_NMDetail`: txDiffuse with alpha, txNormal, txMaps; terrain `ksMultilayer_fresnel_nm`: txDiffuse, txMask with alpha; `ksPerPixelNM` for baked-down geometry), `group_contract` and `contract_problems` (NFR-22), `capped_side` (a preset's texture side caps a bake), `image_difference` (NFR-23 tolerance compare).
- `blender/bake_slots.py`: `slots_group(shader)` builds the group to its contract; `slots_material` starts a material that ends in it; `bake_slots(BakeTarget(objects, uv, side), shader)` bakes every slot (emission, one sample, alpha as a second bake) to uint8 arrays, first row at v = 0, images packed in the .blend.
- `blender/bake_normals.py`: `bake_high_to_low(high, low, reach_m)` (Matt, 18 Dec: bake high-resolution geometry down to normal maps). Returns the map and its coverage.
- `terrain/look.py`: the relief normal map is lazy (one edit, agreed with the coordinator).
- Tests: `tests/test_bake_slots.py`, `tests/blender/test_bake_slots.py` (a known graph baked and compared with the expected image; shared atlas; two bakes equal), `tests/blender/test_bake_normals.py` (a ramp tilts the map by its slope; out of reach stays flat).
- Nothing in the package changes yet: the build still uses `blender/bake.py` for the road AO. kn5 sizes are as main (Cholla 164.7 MB, Larkspur 189.0 MB at 680f028).

## Next (PR 2 and 3, for a fresh thread)

1. Road: build `blender/materials.py` `asphalt` on `slots_material(ROAD)` (wear colour x AO into txDiffuse, paint into txDiffuseAlpha, wear normal into txNormal, maps into txMaps) and make `_bake` in `blender/steps.py` take the kn5's road textures from `bake_slots` (today `build/road_look.py` composes them in numpy). Compare with today's textures by `image_difference`; byte-identity tests of the road textures then change on purpose, say so. Do not restructure `_read` or `_plan` in steps.py (terrain-cleanup thread edits them).
2. Terrain: same with `slots_material(TERRAIN)`: macro to txDiffuse, layer weights to txMask. The relief normal map has no slot on `ksMultilayer_fresnel_nm` (txDetailNM is tiled); options: a cavity tone from `lost_relief` multiplied into the macro, or decimated rings on `ksPerPixelNM`.
3. Lighting: sun direction from `sky.timeH`, `date`, `location`, `northDeg` (else `meta.geo`, else a look-package default), a sun lamp for a shadow bake multiplied with the AO; report which source was used (FR-40).
4. High-to-low wiring: tag a low object with the high objects it is baked from, run `bake_high_to_low` for each in the bake step, hand the map to the kn5 material's txNormal (scatter rocks and props are the first users; LODs share the LOD0 map).
5. Weight (coordinator, 18 Dec): the bake must shrink, not grow, the kn5. Cap every bake with `capped_side(side, preset texture side)`; the presets have only `textureMiB` today (budget files belong to the cleanup thread and T-122). Report kn5 size per preset in the PR.
6. Library: slots groups and materials saved to a versioned .blend in one binaries area (NFR-24), with the contract check run on the file in CI.

## Reviewer's notes on PR 1 (#128), to fix first in PR 2, before a package path uses the bakes

- `bake_slots._bake_input` reads only `active_material`: bake every material slot of an object, and refuse an object with no material with a clear error.
- Both bakes change the scene's render engine, samples and bake margin and never restore them: save and restore.
- `bake_normals._bake_node` leaves behind the material it creates for a bare low mesh: remove it (or keep it on purpose and say so).
- `BakeTarget.side` is unchecked: run it through `capped_side` (power of two, inside the cap) in `bake_slots` and `bake_high_to_low`.
- Smaller: move `AC1_MAX_SIDE` (4096) into `profiles/ac1.json`; name the 2.0 ray-distance factor in `bake_normals`; add a run-twice determinism test for the normal bake.

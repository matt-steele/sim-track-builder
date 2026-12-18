# Bake pipeline: shader graphs to stock-shader texture sets

**Done when:** road and terrain materials are authored as node graphs and baked to the stock AC1 shaders' texture slots, with high-resolution geometry baked to normal maps, tolerance-compared in CI

**Tickets:** T-117.

**Stack:** #128 (merged), PR 2 (this branch).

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

## What exists (PR 2 of 3)

- The reviewer's seven notes on #128 are fixed: every material slot is baked and a bare object refused (`bake_scene.bake_materials`); both bakes run inside `bake_scene.baking`, which puts the render settings and selection back; a bare low mesh is handed back bare; sides go through `capped_side`; the largest side is `maxTextureSide` in `profiles/*.json` (a compat check on every package too); `RAY_REACH_FACTOR` is named; the normal bake is checked twice the same.
- Road: `materials.asphalt` carries the road's slots node beside its preview graph (wear colour x AO^2.2 to txDiffuse, paint to its alpha, wear normal, maps). `steps._bake` bakes the AO, then `bake_slots` at the wear side, and `RoadLook.baked` becomes the kn5's three atlas textures (`road_look._baked_textures`). `stb-plus export` without Blender still composes them in numpy.
- `bake.fill_uncovered`: texels outside the UV islands are filled from the nearest baked ones (pull-push); normal bakes leave them flat. `bake_slots.kept_slots` reads the finished slots back from the .blend (the byte-identity test uses it).
- `bake_scene.as_one`: objects sharing an atlas are baked as one joined copy (Blender costs about 4 s an object a bake at 4096; the 17 Cholla chunks took 76 s a slot, now about 5 s).
- Sun: `bake.document_sun` (sky fields, else `meta.geo`, else a default; never fails) and `bake_scene.add_sun`, a lamp hidden from renders; the report has `sun` and `bake`.
- Measured on Cholla against the composed textures, inside the UV islands: diffuse mean 0.12 levels (0.9% of texels over 4, at island edges), maps mean 0.10. kn5 size unchanged (163.4 MB): same sides and formats.

## What exists (PR 3 of 4)

- Terrain: `blender/bake_terrain.py` adds the multilayer shader's slots node to the material `blender/terrain.py` built (macro to txDiffuse, layer weights to txMask and its alpha) and `bake_stage.bake_terrain_part` bakes it at `paint_px`; `terrain.baked_textures` swaps the baked mask and macro into the plan's paint. The lost relief is shade in the macro (decision); its map is baked at `TerrainPart.relief_px` (`TerrainPaint.relief_px`). Bake images are scoped (`BakeTarget.scope`: `stb_bake_terrain_txMask`), so the road's and the terrain's do not collide. The editor's ground keeps its painted mask and macro.
- High to low: `bake_stage.tag_low(low, high, reach_m, side)` tags; `bake_tagged` bakes each with `bake_high_to_low`; `steps._compose` hands the maps to `bake.with_normals` (txNormal of the low object's kn5 material; report `bake.normals` and `bake.normalsInKn5`). No stage tags anything yet, so no kn5 changes from it. `scatter_assets.bake_detail` uses `bake_high_to_low` (the pack is not rebuilt).
- `steps._bake` moved to `blender/bake_stage.py` (`bake_all`).
- #135's reviewer notes done here: export versus Blender build logged, `as_one` cleans up on a failed join, one `BAKE_MARGIN_PX`, `sun.zoneGuessed` in the report.
- Byte-identity test: the plan side takes the terrain's `kept_slots` too (still circular on bake content, see Next 2).

## Next (PR 4)

1. Weight: pass each preset's texture side as `capped_side`'s limit (road, terrain, tagged normals); report kn5 size per preset against the AC1 budgets (Cholla is 163.4 MB).
2. A fixture test with a threshold for baked versus composed road textures (Cholla in-island mean was 0.12 levels) and baked versus painted terrain mask.
3. Library: slots groups and materials saved to a versioned .blend in one binaries area (NFR-24), contract check on the file in CI.
4. Previews (`blender/preview.py`) take `stb_sun` and unhide it. The old AO bake could use `as_one`.
5. First users of `tag_low`: kerbs, barriers and props with high-resolution sources (their stages belong to other slices).

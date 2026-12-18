# Bake pipeline: shader graphs to stock-shader texture sets

**Done when:** road and terrain materials are authored as node graphs and baked to the stock AC1 shaders' texture slots, with high-resolution geometry baked to normal maps, tolerance-compared in CI

**Tickets:** T-117.

**Stack:** #128, #135, #140, #143 (merged), PR 5 (library, this branch).

## What changed

## Status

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

## What exists (PR 4 of 5)

- Weight: each preset has `bakeSidePx` (low 1024, medium 2048, high 4096; `Preset.bake_px`). `bake_stage.bake_limit` reads it from the plan's preset; the road's slots, the terrain's mask and macro and every tagged normal map bake at `capped_side(side, limit)`. Report: `bake.limitPx`.
- Cholla (with the ingest artefact, as delivered), kn5 size and textures against the preset budgets (placeholders, NFR-8):

  | Preset | kn5 | Textures | Texture budget | Road side | Terrain side |
  | --- | --- | --- | --- | --- | --- |
  | low | 124.3 MB | 71.9 MiB | 256 MiB | 1024 | 1024 |
  | medium | 137.4 MB | 84.4 MiB | 512 MiB | 2048 | 2048 |
  | high (default) | 164.7 MB | 110.4 MiB | 1024 MiB | 4096 | 2048 |

  Triangles (1.01M) and draw calls (668) are the same on every preset: presets change LOD distances only. The rest of the kn5 is about 49 MB of meshes and about 68 MiB of textures no bake makes (scatter atlases, run-off and area diffuses, packs).
- Fixture test (`tests/blender/test_scene_export.py`, baked build): the road's baked slots against `road_look`'s numpy composition and the terrain's baked mask against the painted mask's DDS, inside the UV islands (`bake.uv_islands`, from the scene objects' UVs, inset 2), mean at most 0.2 levels, at most 0.2% of texels off by more than 4. Cholla: mean at most 0.013, 0.0006% off. `image_difference` takes a `where` mask.
- #140's reviewer notes: the compose step's normal-map path is `bake.models_with_normals` (unit-tested); `scatter_assets.bake_detail` now turns green round with the flipped v (test bakes one surface both ways; decision logged); normal maps stay BC1 (BC3's colour block is the same; decision logged).
- Previews (`blender/preview.py`) light with `add_sun(document_sun(document))`, rendered; the `.blend`'s lamp stays hidden from renders.

## What exists (PR 5 of 5)

- Library (NFR-24): `assets/library/blend/stb_bake_slots.blend` holds every stock shader's slots group and a template material (`stb_template_<shader>`: the group wired to the output); `library.json` beside it records the version (`LIBRARY_VERSION`), the Blender that wrote it, the file's sha256, each group's inputs and outputs (`group_outputs`: one `Shader`) and each template's shader.
- Builds append from it (`blender/slots_library.py`): `slots_group` is `library_group` (appended once, checked against its input and output contract and `LIBRARY_VERSION`, refused if either drifts); `slots_material` copies the template. Nothing builds a slots group at run time any more; `blender/slots_build.py` writes the file, run by `scripts/assets/build_blend_library.sh` (raise `LIBRARY_VERSION` first).
- Checks: the `library` gate runs `stb_plus.bake.library_problems` (hash, version, contracts, templates) without Blender; `tests/blender/test_slots_library.py` opens the committed file and reads each group's real inputs, and writes a fresh library and checks it.
- No change to the package: the groups are the same graphs.

## Next

1. The terrain's scene material reads the painted mask and macro from their BC3/BC1 DDS, so the bake re-encodes decoded texels (generation loss). Feed `blender/terrain.py`'s images from the uncompressed paint (the scene builders' owner, T-133's area).
2. Rebuild `tier2_scatter_desert`'s rock normal with the fixed `bake_detail` (needs the scans).
3. Matt's AC window: which way AC1 reads a normal map's green (our maps lean green towards +v of the kn5 UVs); the frame rate on low versus high.
4. The old AO bake could use `as_one`. First users of `tag_low`: kerbs, barriers and props with high-resolution sources (other slices).
5. Size beyond the bakes: the 49 MB of meshes and the non-baked textures (duplicate textures in the kn5: paved and service detail, steel) belong to compose and the dressing stages.
6. The gate checks the groups' sockets, not their inner wiring: a graph change rebuilt without raising `LIBRARY_VERSION` stays green (reviewer note on #146, optional; a recorded graph listing would close it).
7. Other node groups (the edges' `STB Edge Relief`, built at run time in `blender/edge_relief.py`) can move into the same binaries area the same way; their owners' slices.

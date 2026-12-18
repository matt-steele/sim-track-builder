# Terrain: displacement and erosion

**Done when:** Cholla and Larkspur terrain beyond the editor's ground is displaced on a dense working grid and eroded (hydraulic and thermal, zero at the border) from the terrain inputs in the STB source collection, takes the next-best source when a packet has no heightmap, stays within the preset budgets, and the border and conform checks pass

**Tickets:** T-116.

**Stack:** PR 1 merged (#121); PR 2 open (#122); PR 3 of 3 open on top of it (masks into paint and scatter, baked normal map).

## What changed

PR 1 (core, no Blender):

- `terrain/erosion.py`: hydraulic (virtual pipes) and thermal (talus) erosion of a height grid in numpy, masked, clamped, the same on every run. `ErosionOptions`: strength, seed, steps, thermal steps, cut limit.
- `terrain/working.py`: the working grid (square raster of the whole ground, cells 8 m or finer, side a power of two from 64 to 1024). Mask: zero inside the border, in over 60 m, out from 420 m to 720 m. Keeps base, eroded, flow and mask; `change_at` hands the change to the vertices.
- `terrain/shape.py`: `terrain.relief`, `points` and `curves` as a height field, the next-best source. Near: heightmap, else shape, else the border's heights. Far: open data, else the shape without relief under 250 m, else flat.
- `build_terrain`: picks the sources (`TerrainBuild.height_sources`), erodes (`TerrainBuild.work`); `TerrainOptions.erosion` (None or strength 0 turns it off); `TerrainSources.shape`, filled by `terrain_sources`.
- Report: `terrain.heightSources` and `terrain.erosion` (grid side, cell, deepest cut, highest fill, eroded share).
- `source/fields.py`: `terrain.relief`, `terrain.points`, `terrain.curves` join `READERS` (three lines, as the import slice's note asks).

PR 2 (scene inputs, choices):

- `terrain/scene.py`: `SceneTerrain` (the scene's records) to `TerrainSources`. An object within 1 cm of its document item uses the item's numbers (untouched scene = document, to the bit); moved, resized, copied or hand-made objects count as they stand.
- `blender/terrain_inputs.py`: reads the heightmap image, `stb_terrain`, terrain point empties and terrain curve objects from STB source (`read_terrain`). Steps now run read, scene, source (reads the terrain back), plan; the plan takes `scene_terrain_sources`.
- `terrain_shape` sums points and curves in a fixed order, clamps roughness to 0..1, drops points and curves that are not finite; `shape_field` widens its node spacing past 4 million nodes (reviewer's notes on #121).
- `BuildChoices.erosion` (0 to 3) and `erosion_seed`; `--erosion`, `--erosion-seed`; two fields in the panel's Choices.

PR 3 (masks, baked normal map):

- `terrain/work_masks.py`: `work_masks(work)` gives wash (from the grid's flow), crest, hollow (convexity of the eroded grid) and steep, each 0..1 and zero off the grid (`cover` fades over its last 6 cells). `on_landform` mixes the grid's washes and convexity into the paint's `Landform` by that cover; D8 washes stay beyond the grid and when erosion is off.
- Scatter: a rule's optional `landformWeights` (`scatter/landforms.py`) scale its density by those masks; `Site.landforms_at` comes from `terrain_extras`. Desert and temperate packs: grass and shrubs thin in beds and thicken in hollows, rocks and boulders gather in beds and on steeps. No weights or no grid: placement as before, to the bit.
- `terrain/normal_bake.py`: the grid refined twice (0.3 m noise, beds sunk 0.35 m, both by the erosion mask) minus the mesh surface is the relief the rings lose; its slopes over the terrain's UV frame are `TerrainPaint.relief_normal` (uint8 RGBA, +u red, +v green). `blender/terrain.py` `_relief_normal` adds it to the terrain material, summed with the detail normal. It is not in the kn5: the stock multilayer shader has no slot (decision logged).
- #122 follow-ups done here: `terrain_shape` drops a relief whose heightM, featureM or roughness is not finite; the repeat command keeps `--erosion` exact (`repr`, was `:g`).

## Status

- Cholla: heightmap near, shape far; 512 grid at 5.1 m; deepest cut 2.5 m, fill 1.9 m; vertices move -1.9 to +1.8 m; border unmoved; 24,574 vertices as before; terrain build about 6 s (was under 1 s).
- Larkspur (no heightmap): shape near and far, so its 16 m relief carries on past the editor's ground instead of a flat sheet; 512 grid at 5.5 m; cut 1.2 m.
- Tests that check heights from the sources alone pass `erosion=None`, as they already passed `relief_detail=False`.

## Next

- #122 follow-ups still open (not started; for a fresh thread): `terrain/scene.py` `scene_heights` returns None on a bad heightmap while the export raises FieldError (make them agree); artefact errors surface only after the scene is emptied (read the artefact in the read step of `blender/steps.py`); the 20 m relief octave aliases when `shape_field` spacing passes 10 m on long tracks.
- Baked map: Cholla's lost relief is small (1st to 99th percentile -0.42 to +0.33 m, slopes to 9%), so the map is subtle at a 1024 paint; a cavity tone from the same `lost_relief` in the macro would carry it into AC. Budgets per preset for the map's side are not set (it takes the paint's side).
- Known: on a long even slope the flow shows parallel rills (partly the splat raster's stripes); a rasteriser for the base grid would clean it. The plateau step round Cholla where the heightmap hands over to the far heights is older than this slice.
- Proposal for Matt (schema, by the editor's project): always export `terrain.heightmap`, also for relief tracks, so the land beyond the ground continues hill for hill.

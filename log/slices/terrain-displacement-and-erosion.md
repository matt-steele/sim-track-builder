# Terrain: displacement and erosion

**Done when:** Cholla and Larkspur terrain beyond the editor's ground is displaced on a dense working grid and eroded (hydraulic and thermal, zero at the border) from the terrain inputs in the STB source collection, takes the next-best source when a packet has no heightmap, stays within the preset budgets, and the border and conform checks pass

**Tickets:** T-116.

**Stack:** PR 1 merged (#121); PR 2 of 3 open (scene inputs, erosion choices); PR 3 below is not started.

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

## Status

- Cholla: heightmap near, shape far; 512 grid at 5.1 m; deepest cut 2.5 m, fill 1.9 m; vertices move -1.9 to +1.8 m; border unmoved; 24,574 vertices as before; terrain build about 6 s (was under 1 s).
- Larkspur (no heightmap): shape near and far, so its 16 m relief carries on past the editor's ground instead of a flat sheet; 512 grid at 5.5 m; cut 1.2 m.
- Tests that check heights from the sources alone pass `erosion=None`, as they already passed `relief_detail=False`.

## Next

- PR 3 starts from main once PR 2 merges (or stacks on its branch). Touch points: `terrain/landform.py` (`drained_area`, `wash_strength` on a 512 raster of the mesh: replace by `TerrainBuild.work.flow`, resampled with `relief.sample_grid`), `terrain/weathering.py` `strengths`, `terrain/look.py` `paint_terrain`, `build/scatter_terrain.py` `terrain_extras` (density from flow and slope), `blender/terrain.py` `_detail_normal` for the baked map.
- PR 3: the working grid's flow, slope and curvature drive the paint (washes from `work.flow` instead of D8 on the mesh raster) and scatter density; fine displacement on the grid and a normal map baked from it for the detail the rings lose (needs a normal slot on the terrain shader: check `profiles/ac1.json` and `docs/reference/AC1-SHADER-RECIPES.md`); budgets per preset.
- Known: on a long even slope the flow shows parallel rills (partly the splat raster's stripes); a rasteriser for the base grid would clean it. The plateau step round Cholla where the heightmap hands over to the far heights is older than this slice.
- Proposal for Matt (schema, by the editor's project): always export `terrain.heightmap`, also for relief tracks, so the land beyond the ground continues hill for hill.

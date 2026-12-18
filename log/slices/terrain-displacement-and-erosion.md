# Terrain: displacement and erosion

**Done when:** Cholla and Larkspur terrain beyond the editor's ground is displaced on a dense working grid and eroded (hydraulic and thermal, zero at the border) from the terrain inputs in the STB source collection, takes the next-best source when a packet has no heightmap, stays within the preset budgets, and the border and conform checks pass

**Tickets:** T-116.

**Stack:** PR 1 of 3 open (core); PRs 2 and 3 below are not started.

## What changed

PR 1 (core, no Blender):

- `terrain/erosion.py`: hydraulic (virtual pipes) and thermal (talus) erosion of a height grid in numpy, masked, clamped, the same on every run. `ErosionOptions`: strength, seed, steps, thermal steps, cut limit.
- `terrain/working.py`: the working grid (square raster of the whole ground, cells 8 m or finer, side a power of two from 64 to 1024). Mask: zero inside the border, in over 60 m, out from 420 m to 720 m. Keeps base, eroded, flow and mask; `change_at` hands the change to the vertices.
- `terrain/shape.py`: `terrain.relief`, `points` and `curves` as a height field, the next-best source. Near: heightmap, else shape, else the border's heights. Far: open data, else the shape without relief under 250 m, else flat.
- `build_terrain`: picks the sources (`TerrainBuild.height_sources`), erodes (`TerrainBuild.work`); `TerrainOptions.erosion` (None or strength 0 turns it off); `TerrainSources.shape`, filled by `terrain_sources`.
- Report: `terrain.heightSources` and `terrain.erosion` (grid side, cell, deepest cut, highest fill, eroded share).
- `source/fields.py`: `terrain.relief`, `terrain.points`, `terrain.curves` join `READERS` (three lines, as the import slice's note asks).

## Status

- Cholla: heightmap near, shape far; 512 grid at 5.1 m; deepest cut 2.5 m, fill 1.9 m; vertices move -1.9 to +1.8 m; border unmoved; 24,574 vertices as before; terrain build about 6 s (was under 1 s).
- Larkspur (no heightmap): shape near and far, so its 16 m relief carries on past the editor's ground instead of a flat sheet; 512 grid at 5.5 m; cut 1.2 m.
- Tests that check heights from the sources alone pass `erosion=None`, as they already passed `relief_detail=False`.

## Next

- PR 2: the Blender terrain step reads its inputs from the STB source collection (heightmap image, `stb_terrain` setting, terrain point empties, terrain curve objects) into `TerrainSources`, and the plan takes its terrain from that step; a Blender test that the scene's inputs equal the document's (the package must stay byte-identical to `stb-plus export`). Erosion strength and seed in `BuildChoices`, the CLI and the panel.
- PR 3: the working grid's flow, slope and curvature drive the paint (washes from `work.flow` instead of D8 on the mesh raster) and scatter density; fine displacement on the grid and a normal map baked from it for the detail the rings lose (needs a normal slot on the terrain shader: check `profiles/ac1.json` and `docs/reference/AC1-SHADER-RECIPES.md`); budgets per preset.
- Known: on a long even slope the flow shows parallel rills (partly the splat raster's stripes); a rasteriser for the base grid would clean it. The plateau step round Cholla where the heightmap hands over to the far heights is older than this slice.
- Proposal for Matt (schema, by the editor's project): always export `terrain.heightmap`, also for relief tracks, so the land beyond the ground continues hill for hill.

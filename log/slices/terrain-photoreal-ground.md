# Terrain: photoreal ground

**Done when:** on Cholla r2 the editor's ground and the terrain draw the region's CC0 ground scans (desert for arid tracks, temperate for green ones) under AC1's stock multilayer shader, mixed by a noise-broken land-cover mask under a baked macro (colour variation and ambient occlusion) in a UV frame that holds the whole terrain, so the renders show no tile repeat, no pale tint and no square where the editor's ground ends; physics unchanged, budgets and output checks pass.

**Tickets:** T-79 (regional packs), T-80 (anti-tiling mask and macro), T-81 (baked AO), T-82 (own UV frame, editor's ground restyled, wiring and checks). Requirements FR-8, FR-9, FR-13, FR-18, FR-22, NFR-4, NFR-5.

**Stack:** one PR (the core, packs and wiring change the same few functions; split would leave main painting with a pack that no longer exists).

## What changed

- `assets/packs/tier2_terrain_arid` and `tier2_terrain_temperate` replace `tier2_terrain`.
- `stb_plus.terrain`: `noise` (integer-hashed value noise on grids), `relief` (height raster by push-pull, AO), `ground` (the mask and macro fields), `material` (both ground materials, shared layer textures), `look` (the terrain's own frame; paints the terrain and the editor's ground).
- `build`: `prepare_terrain(..., region)`, `painted_part` (repaint), `terrain_and_scatter` (one call for both, same region), `restyled_editor_ground` in the kn5, the editor's ground material in the output check; physics `MeshData` carry their UVs and material name for the .blend.
- `blender/terrain.py`: the multilayer material with `magicMult` and the detail normal map, also on the editor's GRASS objects.

## Shared files

`build/export.py`, `blender/pipeline.py`, `build/plan.py` (`physics_data` split out of `prepare`), `build/scatter_terrain.py`.

## Status

- Cholla r2 with the ingest artefact: `stb-plus export` passes every check (see the PR for numbers and renders).

## Follow-ups

- Slope-aware layers (rock on steep faces) need a rock layer the four-layer shader has no room for; revisit with `ksMultilayer_fresnel_nm4` if Formula Libre confirms it.
- Water, snow and built-up land cover still draw as bare.

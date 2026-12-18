# Vegetation: photoreal rocks, shrubs and grass

**Done when:** on Cholla r2, the scatter draws scanned CC0 rocks (decimated, colour and normals baked) and alpha-tested shrub and grass cards rendered in Blender from CC0 scans, with density weighted by land cover, within the High budgets and with a smaller package than the code-made scatter (46 MB zipped), every output check passing.

**Tickets:** T-65 (core), T-66 (pack and asset bake), T-67 (terrain land cover and ground). Requirements FR-8, FR-9, FR-18, FR-25, NFR-4, NFR-5, NFR-8.

**Stack:** each PR based on the one before.

1. Scatter core for photoreal assets: pack models, foliage cards, per-variant footprints, land-cover weights, looks, coverage-keeping alpha mips (T-65).
2. The photoreal desert pack and the reproducible Blender asset bake (T-66).
3. Scatter on the terrain: land cover from the ingest artefact, terrain mesh as ground (T-67).

## Shared files

`core/packs.py` (models list), `core/dds_encode.py` (opt-in `alpha_ref`), `build/kn5_scatter.py`, `blender/scatter.py`; PR 3: one line each in `build/export.py`, `blender/pipeline.py` and `build/__init__.py` (`with_terrain_scatter` after `prepare_terrain`).

## Status

- PR 1: core only; the desert pack still draws the procedural shapes.
- PR 2: `stb-plus export` on Cholla r2 passes every check with 17,584 grass clumps, 3,235 shrubs, 1,675 rocks and 120 boulders; package 30.2 MB zipped (code-made scatter: 46 MB), High budgets pass. The asset bake takes about 3 minutes (`scripts/assets/build_scatter_pack.sh`).
- PR 3: with terrain and the Cholla ingest artefact: 17,928 grass clumps, 4,237 shrubs, 2,363 rocks, 340 boulders on the editor's ground and the terrain; 0.97 M drawn triangles, 453 draw calls; 39.6 MB zipped with the terrain.

## Next

- Queue for Matt's AC window: card look under AC's sun (rounded normals, alpha test at 0.5), density, whether the dry-grass tint reads right.
- Spare atlas cells: seven free rock cells for more boulder variety; a second shrub species once the dark Rooibos/Othonna renders are understood.
- Low-detail rock variants for the far LOD band.

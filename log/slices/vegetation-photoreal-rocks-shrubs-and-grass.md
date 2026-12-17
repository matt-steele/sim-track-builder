# Vegetation: photoreal rocks, shrubs and grass

**Done when:** on Cholla r2, the scatter draws scanned CC0 rocks (decimated, colour and normals baked) and alpha-tested shrub and grass cards rendered in Blender from CC0 scans, with density weighted by land cover, within the High budgets and with a smaller package than the code-made scatter (46 MB zipped), every output check passing.

**Tickets:** T-65 (core), T-66 (pack and asset bake), T-67 (terrain land cover and ground). Requirements FR-8, FR-9, FR-18, FR-25, NFR-4, NFR-5, NFR-8.

**Stack:** each PR based on the one before.

1. Scatter core for photoreal assets: pack models, foliage cards, per-variant footprints, land-cover weights, looks, coverage-keeping alpha mips (T-65).
2. The photoreal desert pack and the reproducible Blender asset bake (T-66).
3. Scatter on the terrain: land cover from the ingest artefact, terrain mesh as ground (T-67).

## Shared files

`core/packs.py` (models list), `core/dds_encode.py` (opt-in `alpha_ref`), `build/kn5_scatter.py`, `blender/scatter.py`.

## Status

- PR 1: core only; the desert pack still draws the procedural shapes.

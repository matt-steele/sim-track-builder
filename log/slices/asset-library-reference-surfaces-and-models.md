# Asset library: reference, surfaces and trackside models

**Done when:** `docs/reference/` holds the real-track visual reference and the AC1 stock-shader recipes, and `assets/library/` holds a checked material catalogue on stock AC1 shaders, regional CC0 surface packs (photoreal scans, licence files) and own-work procedural trackside models with generated textures, all passing the licence and library checks in CI, with preview renders delivered.

**Tickets:** T-42 (reference), T-43 (catalogue and checks), T-44 (regional surface packs), T-45 (trackside models), T-46 (generated textures and previews). Requirements FR-25, FR-9, FR-13, NFR-4, NFR-5, NFR-7.

**Stack:** each PR based on the one before.

1. Visual reference in `docs/reference/` (T-42).
2. `stb_plus.library`: catalogue of material recipes on stock AC1 shaders, loaded and checked; licence gate covers library packs (T-43).
3. Regional CC0 surface packs: run-off, asphalt wear, temperate, Mediterranean and arid ground sets (T-44).
4. Own-work procedural trackside models with low-detail variants (T-45).
5. Generated textures for the models and preview renders (T-46).

The library adds no pipeline code: the terrain, scatter, presets and edge-materials threads
integrate it (tickets for that are in the tracker).

## Status

- PR 1 (#30): reference written (three files, sources listed).
- PR 2 (#32): `stb_plus.library` catalogue and check, three flat paint materials, licence gate over library packs.
- PR 3 (#38): five CC0 surface packs (16 Poly Haven scans, 12.6 MB) and 13 surface materials: three regional terrains, gravel and sand traps, a service road, four asphalts and three painted run-offs.
- PR 4 (#39): 11 own-work models with low variants (38 to 384 triangles each), `surfaces_structures` pack (concrete, corrugated metal), 16 prop and sign materials, OBJ export for viewing.
- PR 5 (#47): generated sign textures (six, weathered, own-work stroke digits), catalogue `generated` sources, temperate grass graded green. Previews in the project files under `asset-library-reference-surfaces-and-models/` (scene, model line-ups high and low, surfaces sheet, signs, OBJ zip).
- PR 6: props share the edges pack's galvanised steel through a `stylePack` catalogue source (T-62); `build_gantry(span_m)` fits the start gantry to a track's width for the placement slice (T-57).

## For Matt's AC window (once a stage places them)

- Painted run-off brightness (flat colour over the aged-asphalt grain).
- Ground sets at AC's viewing distance: tiling, the temperate grass grade.
- Sign legibility at speed (distance boards are 256 px).

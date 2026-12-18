# Scatter: rule-based desert rocks, shrubs and grass

**Done when:** on Cholla r2, rocks, shrubs and grass clumps from a CC0 pack are placed by seed-deterministic rules (distance from the road edge, slope, land cover) by probing the built ground meshes, merged into one mesh per kind per chunk along the centreline, present in the .blend and the kn5, and an output check proves none sits on road, kerb, run-off, gravel, sand or pit surfaces.

**Tickets:** T-39 (core), T-40 (pack, shapes, merging), T-41 (plan, kn5, .blend, check). Requirements FR-8, FR-13, FR-22, NFR-5, NFR-8.

**Stack:** each PR based on the one before.

1. Scatter core: rules from a pack manifest, the batched ground probe, seeded tile placement (T-39).
2. Procedural shapes, merging per kind per chunk, the output check and the CC0 desert pack (T-40).
3. Scatter in the plan, the kn5 and the .blend (T-41).

## Status

- `stb-plus export` on Cholla r2 passes every output check with 4,548 grass clumps, 3,752 shrubs, 1,417 rocks and 119 boulders: about 100 merged meshes, 0.8 M triangles before LOD. Placement takes about 5 s; the export about 60 s (was about 45 s).

## Next

- Terrain slice: add its meshes to the ground and its `LandCoverMap.classes_at` as the class rule's input, once its plan field is on main.
- Presets slice: per-preset LOD rows for `polish_scatter_grass`, `_shrub`, `_rock`, `_boulder`, and maybe a density scale.
- Photoreal pass: decimated scanned rocks and alpha-tested foliage cards in an atlas; normal maps (`ksPerPixelNM`).
- Queue for Matt's AC window: the scatter's look and density, whether LOD fades by mesh centre as assumed.

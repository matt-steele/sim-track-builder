# Terrain: land-cover ground beyond the editor's

**Done when:** on Cholla r2, the polished package and the .blend carry a terrain mesh from the editor's ground out to 1.2 km that shares the ground's border vertices exactly, takes the document's heights near the track and the ingest artefact's real heights far out, and draws with a stock multilayer material whose layers follow land cover (CC0 pack, licence shipped); physics unchanged and the output checks prove it in CI.

**Tickets:** T-47 (core), T-48 (look), T-49 (wiring). Requirements FR-8, FR-9, FR-13, FR-18, FR-22, NFR-4, NFR-5.

**Stack:** each PR based on the one before.

1. `stb_plus.terrain`: the ground's border, rings and zipper, the height model, the land-cover map (T-47).
2. The Tier 2 terrain pack and the terrain look: mask and macro textures, the material (T-48).
3. Terrain in the plan, kn5, .blend and CLI; output checks (T-49).

## Shared files

`build/plan.py`, `build/export.py`, `build/__init__.py`, `blender/pipeline.py`, `cli.py`: one small call or field each. Announced to the scatter, LOD and edge-materials threads on 17 Dec. Scatter reads land cover through `LandCoverMap.classes_at`.

## Status

- PR 1: Cholla r2 with the document's heights only: 862 border vertices, 17 rings to 1.2 km, 6,152 vertices, 11,396 triangles, all facing up, under 1 s. The ring next to the border rises from it by the document's own rise, within 0.28 m. Real data (`stb-plus ingest --margin 1500`): 387 x 379 nodes, heights 690 to 699 m, 91% bare, 5.6% shrubland, 2.8% built-up.
- PR 2: Cholla with real data: the mask shows Cholla's shrubland north-west and a few built-up patches; paint (mask, material, textures) about 1 s. The terrain adds 4 textures (mask 1.4 MB BC3, three 0.7 MB BC1 layers) and one material.
- PR 3: `stb-plus export` on Cholla with the artefact passes every output check in 38 s (high preset: 350,890 triangles drawn, 348 draw calls, 16 materials, 17.5 MB textures). The headless .blend build passes in 121 s. Seam checks catch a crack, an overlap, a missing or empty group, a non-stock shader and an unreadable texture.

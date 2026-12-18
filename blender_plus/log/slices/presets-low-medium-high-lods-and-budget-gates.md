# Presets: Low/Medium/High LODs and budget gates

**Done when:** `stb-plus export --preset low|medium|high` on Cholla r2 writes that preset's LOD distances onto the meshes this project adds, and fails the export when the package goes over any of the preset's budgets (drawn triangles, draw calls, materials, texture memory, vertices per mesh), with Cholla passing all three and an over-budget package failing in CI.

**Tickets:** T-37 (presets and LODs), T-38 (budget gate). Requirements FR-16, FR-17, FR-13, FR-22, NFR-8.

**PR:** one PR, two commits (the thread works on a single branch):

1. The preset file and its loader, LOD distances on the project's own kn5 groups, `--preset` on export (T-37).
2. The budget gate on the written package, in the export report and the `export` exit code (T-38).

## Status

- PR 1: the kn5 writer already wrote `lodIn`/`lodOut`, so it is unchanged. Polished Cholla r2 before LODs: 340 meshes draw (339k triangles), 15 materials, 28 textures (14.0 MiB), largest drawn mesh 14,528 vertices (the editor's own).

- Commit 2: `stb-plus export --preset low|medium|high` on Cholla r2 passes all three (about 40 s each). Budget use is the same for all three, since the budgets count the whole package: 339,494 drawn triangles, 340 draw calls, 15 materials, 13.4 MiB of textures, largest drawn mesh 14,528 vertices. The 40 edge meshes get `lodOut` 514 to 601 m on Low and 1,514 to 1,601 m on High; the 17 road chunks stay always drawn. An export with a one-draw-call budget fails with `budget drawCalls: ... over 1 in the tight preset` (`tests/test_budgets.py`).
- Formula Libre's provisional profile warns on LOD distances (it lists none); warnings never fail an export, and AC1 confirms it reads them.

- Follow-up (T-50): `lodInM` lets a `*_lod1` group take over where its near group stops; rows for the library's `polish_props` and `polish_structures` and their `_lod1` groups. Nothing places those models yet, so Cholla's package is unchanged.

## Next

- Real budgets: Matt's reference GPU and frame rate (NFR-8, brief open question 8).
- The Blender build (`scripts/blender/build.sh`) uses the default preset; a `--preset` there if wanted.
- Budgets count the whole package as if every mesh drew at once; a per-viewpoint count (LOD-aware) once real numbers exist.

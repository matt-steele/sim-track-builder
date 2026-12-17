# Presets: Low/Medium/High LODs and budget gates

**Done when:** `stb-plus export --preset low|medium|high` on Cholla r2 writes that preset's LOD distances onto the meshes this project adds, and fails the export when the package goes over any of the preset's budgets (drawn triangles, draw calls, materials, texture memory, vertices per mesh), with Cholla passing all three and an over-budget package failing in CI.

**Tickets:** T-37 (presets and LODs), T-38 (budget gate). Requirements FR-16, FR-17, FR-13, FR-22, NFR-8.

**Stack:** each PR based on the one before.

1. The preset file and its loader, LOD distances on the project's own kn5 groups, `--preset` on export (T-37).
2. The budget gate on the written package, in the export report and the `export` exit code (T-38).

## Status

- PR 1: the kn5 writer already wrote `lodIn`/`lodOut`, so it is unchanged. Polished Cholla r2 before LODs: 340 meshes draw (339k triangles), 15 materials, 28 textures (14.0 MiB), largest drawn mesh 14,528 vertices (the editor's own).

## Next

- Real budgets: Matt's reference GPU and frame rate (NFR-8, brief open question 8).
- The Blender build (`scripts/blender/build.sh`) uses the default preset; a `--preset` there if wanted.
- Budgets count the whole package as if every mesh drew at once; a per-viewpoint count (LOD-aware) once real numbers exist.

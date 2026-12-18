# Terrain: review follow-ups

**Done when:** a bad heightmap or ingest artefact is handled the same way in export and Blender, before the scene is emptied; the relief does not alias on coarse shape grids; masks are computed once per build; landformWeights are documented; each preset caps the relief map's size

**Tickets:** T-116.

**Stack:** PR 1 (heightmap and artefact errors), PR 2 (relief aliasing, masks once), PR 3 (landformWeights docs, relief map budget per preset).

## What changed

- PR 1: the scene's heightmap image is checked as export checks the sidecar (one check in `terrain/field.py`) and raises FieldError the same way; the Blender build reads the ingest artefact in its read step, so a bad one fails before the open file is emptied (`tests/blender/test_build_inputs.py`). Packages byte-identical.
- PR 2: the shape field drops relief octaves under two nodes when it is coarser than 10 m (long tracks only); the working grid's masks are computed once per build (`TerrainBuild.masks`), rasterised once, and a scatter rule samples only the landforms it weights.
- PR 3: `docs/reference/SCATTER-PACK-FORMAT.md` documents the scatter section, `landformWeights` included; each preset sets `terrainReliefPx`, carried to `TerrainPart.relief_px` (never past the paint's side).

Cholla and Larkspur `stb-plus export` packages are byte-identical to main's with all three PRs.

## Status

## Next

- The bake slice's new relief-map call reads `TerrainPart.relief_px` (low then bakes at 1024).

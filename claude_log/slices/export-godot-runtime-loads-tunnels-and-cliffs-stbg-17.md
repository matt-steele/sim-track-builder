# Export: Godot runtime loads tunnels and cliffs (STBG-17)

**Done when:** A .stbg track's tunnels and cliffs (hole map) load in Godot, with solid collision around the holes, checked in CI on the runtime Godot.

**Status:** merged (PR #529)

## What exists now

- The hole map (tunnel mouths, cliffs) was already encoded into Terrain3D control words (STBG-12). New: the collision-only fallback now cuts the holes too (`TerrainMaps.solid_faces`, a triangle mesh of the squares with no hole corner; the feature then builds it with the adapter's `make_faces_body`). Load stats gain `holes`.
- CI: the runtime check (`tests/runtime_check.gd`) reads the fixture's hole map and requires the loaded `holes` count to match; the fixture already has one hole cell.

## Follow-ups

- Terrain3D hole look is still unchecked in CI (no pin yet, see STBG-12 note). The exporter writes no hole map yet; tunnel and cliff geometry in the .stbg meshes already loads through the mesh feature.

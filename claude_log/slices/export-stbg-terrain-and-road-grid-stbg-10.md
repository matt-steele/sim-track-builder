# Export: .stbg terrain and road grid (STBG-10)

**Done when:** A Blender build run with --stbg writes terrain (height EXR, material, colour maps) and the road surface grid (physics/road_surface.bin) into the handoff, grass maps share the terrain grid, stbg-pack plus stbg-check pass every fixture with no findings, and CI packs a fixture-written handoff; every new function has a unit test (STBG-10)

**Status:** in review (one PR; the reviewer writes the number on merge)

## What exists now

- **Where:** `blender_plus/src/stb_plus/stbg/`: `ground.py` (`Geometry` keeps the collision meshes' world triangles by surface while meshes are written; `LayeredProbe` finds the highest surface under points), `terrain.py` (grid, heights, material and colour maps, manifest `terrain`), `exr.py` (single-channel float32 OpenEXR, ZIPS, no library), `road_grid.py` (the `STBR` file in track space: height above the racing line, surface index, 255 off the road). `build_handoff` calls them through `_ground`; `scatter_parts` takes the terrain grid and draws the grass maps again on it (`ScatterBuild.density_scale` keeps the preset's density for that).
- **What is written:** `maps/terrain_height.exr`, `maps/terrain_material.png` (base slot in R, no overlay), `maps/terrain_color.png`, `physics/road_surface.bin`, and the manifest blocks `terrain` and `road_surface`. Terrain: 4 m cells (grows past 4 M samples), over every drivable collision surface; road grid: 1 m along, 0.5 m across, as wide as the road reaches (at most 120 m a side).
- **Gate:** `blender_plus/scripts/checks/stbg_pack.py` writes a handoff from each fixture that ships its document and packs it with `stbg-pack`; the `stbg-pack` job in `blender-plus.yml` builds the packer and runs it. Passes locally (cholla_ridge, larkspur_downs).
- Decisions: `claude_log/decisions/export-stbg-terrain-and-road-grid-stbg-10.md`.

## Follow-ups

- No hole map or blended slots yet (tunnels and cliffs: STBG-16, STBG-17); terrain colour is a tint per class, not a baked picture.
- Frames in the edited-scene path are still level (STBG-7 follow-up), so road heights there are offsets from the document's line.
- A real Blender build with `--stbg` was not run here (no Blender); the same code runs on the scene models the fixtures stand in for.

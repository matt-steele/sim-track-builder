# Scenery: shared placement layer for kn5 and .stbg (STBG-6)

**Done when:** One placement layer (per-species instance transforms plus grass density, height and colour maps) is built once from the scatter placement, the kn5 scatter meshes are made from it with unchanged exports byte-identical, and it writes the .stbg handoff's placements/*.bin and grass maps.

**Status:** in review (one PR)

## What exists now

- `blender_plus/src/stb_plus/scatter/layer.py`: `PlacementLayer` (one `InstanceSet` per rule plus `GrassMaps`) and `InstanceSet.transforms()` (3x4 world matrices in Godot MultiMesh order). `build_scatter` places once into the layer; `ScatterBuild.layer` keeps it and `kn5_meshes` (in `run.py`) merges the kn5 meshes from it, unchanged.
- `scatter/grass_maps.py`: `build_grass_maps` makes density (share of the thickest grass rule), height (share of the tallest) and colour (dry to lush) from the grass rules on a `MapGrid` (road bounding box, 2 m cells, or the terrain's grid when STBG-10 passes one).
- `scatter/handoff.py`: `handoff_parts(layer, mesh_lods)` returns the `placements/<kind>.bin` (STBP) files, the `maps/grass_*.png` files, the `instances` entries and the `vegetation` object for `handoff.json`. The caller supplies each kind's mesh ids.
- `encode_png` moved from `visual` to `core` (import cycle) and writes 8-bit grey.
- Tests: `tests/test_scatter_layer.py`, `tests/test_png_write.py`.

## Follow-ups

- Call `handoff_parts` from `stb_plus/stbg/handoff.py` (PR #509, the .stbg writer) once it merges: it must export each scatter kind's shapes as GLBs and pass their ids as `mesh_lods`, and merge `instances` and `vegetation` into the document. Not done here to avoid editing the writer before it lands.
- STBG-10 (terrain): pass the terrain grid to `build_grass_maps` so the maps share it, as the format asks.
- Set `dynamic` and `mass` tags (STBG-5 follow-up) are untouched; scatter stays static.

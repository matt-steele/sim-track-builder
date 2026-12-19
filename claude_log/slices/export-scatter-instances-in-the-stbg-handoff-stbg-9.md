# Export: scatter instances in the .stbg handoff (STBG-9) (STBG-9,STBG-6)

**Done when:** The .stbg handoff written by a Blender build carries the scatter as instance sets (one species per used shape variant, with GLB, material and STBP placements) and the grass maps, and the kn5's merged scatter meshes are left out of its meshes; every new function has a unit test (STBG-9, STBG-6 follow-up)

**Status:** merged (PR, see the PR for its number)

## What exists now

- `stbg/scatter.py`: `scatter_parts(scatter, materials, taken)` turns the placed scatter's layer into handoff parts. Each used shape variant is a species (`<kind>_v<n>` when a kind has several): the shape as a GLB at scale 1 (normals worked out when it has none), a material from the pack's look (diffuse and normal maps, alpha cutoff), and its instances split out of the kind's set. `scatter.handoff_parts` (STBG-6) then writes the `placements/*.bin` files, the grass maps and the `instances` and `vegetation` entries.
- `build_handoff(..., Extras(frames, scatter))` merges them; the kn5's merged scatter groups (`scatter_groups`) are skipped so nothing is drawn twice. The Blender build passes `plan.scatter`, which keeps its layer through the scene read-back.
- Fix found on the way: `scatter.handoff.instance_entry` now writes `impostor: null`, which the handoff schema requires.
- Tests: `tests/test_stbg_scatter.py`; `tests/blender/test_stbg_export.py` now checks the handoff against the kn5-derived one with the scatter dropped.
- Decisions: `claude_log/decisions/export-scatter-instances-in-the-stbg-handoff-stbg-9.md`.

## Follow-ups

- Far cards as LOD 1 once `lod_groups` exist; STBG-10 passes the terrain grid to the grass maps.

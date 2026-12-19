# Export: Godot runtime loads three-tier grass (STBG-15)

**Done when:** A .stbg track loads grass in three tiers (near blades, mid clumps, far patches) in Godot from its grass maps, checked in CI by the runtime fixture load; every new function has a unit test (STBG-15)

**Status:** merged (this PR, one PR slice)

## What exists now

- `loader/grass_tiers.gd` (engine-free): the tier table (near, mid, far: cell step, instances per cell, distance range, size) and `build`, which turns the density, height and colour maps plus the terrain heights into multimesh buffers per tier and square tile (tile sides 32, 64 and 128 m, so each node's bounds are local and its visibility range is measured to its own tile). Blades sit on the bilinearly interpolated terrain height. Each tier has an instance budget (300k, 100k, 50k): over it, an even share is kept and the count never passes the limit. Chosen over limiting grass to cells near the road or building tiles on demand, which need a camera-driven loader; that is a follow-up.
- `adapter/grass_adapter.gd`: blade meshes, the tinted material and the multimesh node with visibility-range fades.
- `features/grass_feature.gd`: reads `vegetation.grass` and the terrain height, adds a `Grass` node with one child per tile of each non-empty tier; `track_builder.gd` reports `grass` and `grass_tiers` in the stats.
- CI: the runtime fixture set gains `grass_<version>.stbg`; `runtime_check.gd` fails when its tier count differs from the manifest.
- Map meaning (not in the format doc yet): density byte / 255 fills a cell, height byte / 255 x 0.6 m is blade height, colour map tints.

## Follow-ups

- Use the STBG-14 blade and impostor assets instead of the built-in blade meshes once the manifest names them.
- A wind and distance-blend shader; the tiers only fade by visibility range for now.
- Write the grass map meaning into the format doc at the next format version.

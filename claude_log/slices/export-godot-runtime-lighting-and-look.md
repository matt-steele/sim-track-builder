# Export: Godot runtime lighting and look (STBG-13)

**Done when:** Loading any .stbg fixture with the runtime add-on adds a Lighting node whose sun, sky, fog, exposure and GI mode come from the manifest's lighting block, the sun moves with time of day, and every new function has a unit test (STBG-13)

**Status:** merged (PR #516)

## What exists now

- `loader/sun_position.gd`: engine-free sun elevation and azimuth from hour and latitude (equinox path, the package has no date).
- `features/lighting_feature.gd`: `add` builds a `Lighting` node (sun, `WorldEnvironment`, `VoxelGI` for voxel mode) from the manifest; `set_time_of_day(rig, hour)` moves the sun and fades it below the horizon (dynamic time of day, STBG-3).
- `adapter/engine_adapter.gd`: `make_environment` (procedural or panorama sky, fog, exposure as 2^EV, SDFGI only on Forward+), `make_sun`, `make_voxel_gi`.
- A missing HDRI is reported and the procedural sky used. `TrackBuilder.build` calls it, so every load gets lighting.

## Follow-ups

- Material-class shaders for the runtime (second half of STBG-13), with the Godot visual check in CI.
- Voxel GI mode adds an unbaked `VoxelGI` box; baking at load is not done yet, so it lights nothing until it is.
- A date field in the format for a true sun path (needs a format change).

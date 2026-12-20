# Export: viewer starts at the driving line with sane exposure (STBG-23)

**Done when:** The viewer opens at driver height at the start of the driving line looking along the track, and a Cholla .stbg is not blown out under the default time of day.

**Status:** merged (PR #542)

## What exists now

The .stbg viewer opens at driver height (1.2 m) on the first racing-line sample, else the first spawn, looking along the line (`ViewerApp.start_pose`, `ViewerCamera.place_at_driver` in `godot/addons/stbg_viewer/`); with neither it frames the package as before. Runtime lighting defaults were lowered for every .stbg load: ambient sky 0.4 (`engine_adapter.gd`) and sun 0.9 (`lighting_feature.gd`).

## Follow-ups

- Matt confirms the exposure on Cholla; the two constants are the knobs.

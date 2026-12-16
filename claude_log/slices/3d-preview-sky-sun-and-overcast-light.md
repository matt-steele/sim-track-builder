# 3D preview: sky, sun and overcast light (T-SKY)

**Done when:** The Laguna save shows a real sun for 36.584 N, 121.753 W at the chosen date and time, with sun shadows, sky ambient light, haze and filmic tone mapping in the 3D preview; Clear, Scattered cloud and Overcast presets (overcast with no direct sun and even grey light) and a cloud cover slider change the sky and light; and the export writes `data/lighting.ini` and the geotags.

**Status:** in review (one PR; this thread may push only its own branch)

## What exists now

- **Core** (`stb-core::sky`): `sun_position` (NOAA method), `noon_zenith_deg`, `time_at_elevation`
  (golden hour), `Weather` presets, `SkySettings` (saved as the `sky` field, `editor::sky`, one undo
  step per drag), `light_rig` (sun direction, colour and strength, shadow opacity, sky colours,
  ambient, clouds, fog density, overcast factor, tone), and `ac_sun` and `geotags` for AC.
- **Export:** `data/lighting.ini` always; `geotags` in `ui/ui_track.json` when a place is set.
- **Bridge:** `session/sky.rs` and `sky_api.rs` pass the settings and the rig as JSON
  (`sky_json`, `set_sky_json`, `sky_with_weather_json`, `sky_options_json`).
- **Preview** (`godot/ui/preview3d/`): `sky_rig.gd` lights the scene from the rig (sun with shadows,
  sky ambient, haze, filmic tone); `sky_panel.gd` is the Sky card (place, date, time, zone, north,
  weather, cover, haze, golden hour); `sky_layer.gd` joins them to the track; the Sky toggle is in
  `preview_options.gd`. `shaders/track_sky.gdshader` draws procedural clouds; `track_common.gdshaderinc`
  softens the sun highlight by `sky_overcast`.
- Pictures from the Laguna save: project files `sky/`.

## Follow-ups

- AC check on Matt's PC: does `SUN_HEADING_ANGLE=0` put north at -z? Adjust
  `AC_HEADING_AT_PLAN_NORTH_DEG` if not.
- Not in scope: HDRI skies (S5, not approved), horizon ring (scenery), moving cloud shadows (S7).

# 3D preview: sky, sun and overcast light (T-SKY)

**Done when:** The Laguna save shows a real sun for 36.584 N, 121.753 W at the chosen date and time, with sun shadows, sky ambient light, haze and filmic tone mapping in the 3D preview; Clear, Scattered cloud and Overcast presets (overcast with no direct sun and even grey light) and a cloud cover slider change the sky and light; and the export writes `data/lighting.ini` and the geotags.

**Status:** in progress

## What exists now

- **Core** (`stb-core::sky`): `sun_position` (NOAA method), `noon_zenith_deg`, `time_at_elevation`
  (golden hour), `Weather` presets, `SkySettings` (saved as the `sky` field, `editor::sky`, one undo
  step per drag), `light_rig` (sun direction, colour and strength, shadow opacity, sky colours,
  ambient, clouds, fog density, overcast factor, tone), and `ac_sun` and `geotags` for AC.
- **Export:** `data/lighting.ini` always; `geotags` in `ui/ui_track.json` when a place is set.

## Follow-ups

- AC check on Matt's PC: does `SUN_HEADING_ANGLE=0` put north at -z? Adjust
  `AC_HEADING_AT_PLAN_NORTH_DEG` if not.
- Not in scope: HDRI skies (S5, not approved), horizon ring (scenery), moving cloud shadows (S7).

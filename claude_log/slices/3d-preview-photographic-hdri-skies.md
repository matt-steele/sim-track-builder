# 3D preview: photographic HDRI skies (T-202)

**Done when:** Choosing a bundled CC0 photographic sky (clear, partly cloudy, sunset or overcast) on the Sky card shows it behind the track in the 3D preview, turned so its sun sits where the date and time put the sun, lights the scene from it, and is saved in the .stbtrack; every bundled sky is CC0 with a licence record and the set stays inside a stated size budget.

**Status:** merged (PR #304)

## What exists now

- **Core** (`stb-core::sky::hdri`): `HdriSky` (clearNoon, partlyCloudy, sunset, overcast; saved as `hdri` in the sky settings, left out when procedural), each with its file, the photo's own sun (`baked_sun`), cloud cover and horizon colour. `HdriSky::rig` lights the track from the photo's sun height and cloud and sets `LightRig.hdri` (`{id, file, yaw_deg}`, the turn that puts the photo's sun on the track's). Not exported: AC draws its own sky.
- **Files:** `godot/assets/skies/*.hdr` (CC0 Poly Haven Pure Sky, 2K) and `SOURCES.md` (author, page, licence, size per file). A test keeps files, rows and the 20 MiB budget in step.
- **Preview** (`godot/`): `shaders/track_sky_hdri.gdshader` draws the panorama turned by `yaw_deg` (north is the picture's centre, clockwise), fades to the ground colour below the horizon and holds the sun's spike to a clamp in the cubemap pass so ambient light is not flooded; `sky_rig.gd` swaps the sky material's shader, loads the file once per sky (`load_panorama`, no import step: `Image.load_from_file`) and falls back to the drawn sky if the file cannot be read; the Sky card has a **Photo sky** row (`sky_panel.gd`) and turns the weather and cloud controls off while a photo is chosen.
- **Bridge:** `sky_options_json` lists `hdris` `[{id, label}]`; `sky_json().rig.hdri` carries the look.

## Follow-ups

- A user's own 360 degree photo in the same slot (a save would name a file on one machine, so it needs a copy into the save).

# CSP overlay: extension config in the polished package

**Done when:** every export (`stb-plus export` and the Blender build) writes `extension/ext_config.ini` into the Cholla package, with CSP grass, rain and sky settings for its materials, and the output check passes with the base package files unchanged.

**Tickets:** T-32 (CSP config core), T-33 (written with every export). Requirements FR-15, FR-11 (CSP part), FR-13, FR-22, NFR-4.

**Stack:**

1. `stb_plus.csp`: material roles from mesh names, deterministic INI text, the config's sections (T-32).
2. `export_package` adds `extension/ext_config.ini` to the package and its output check (T-33).

## Status

- Cholla r2: GRASS_FX on `grass` (stops at road, run-off, kerbs and paint, fades on sand and gravel), RAIN_FX for every ground material, and a full-sphere sky (170 m relief).

## For Matt's AC test window (CSP on)

- Grass FX on Cholla's dry grass: density, colour, and that it stops at the road and kerb edges.
- Rain (CSP weather with rain): puddles on the road and run-off, slick paint lines, no reflections on grass.
- From the ridge-top straight, look down into the valley: the sky should reach below the horizon with no hard edge.
- With CSP off, the track must look exactly as before.

## Next

- `[LIGHTING]` multipliers, once the CSP look has been seen.
- Lights, VAO and shader replacements for Tier 2 objects as they land.

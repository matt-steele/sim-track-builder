# Walls and barriers: metal barrier rails in Track Polish (T-022)

**Done when:** The Track Polish (Blender) export builds the metal barrier as three stacked ribbed rails on posts every 10 ft, and the tyre wall as four staggered rows of stacks behind a plain facing, like the editor

**Status:** merged (this PR)

## What exists now

Track Polish (the Blender stage) builds barriers itself, not from the editor's textures, so PR 566's look never reached a polished export (Matt saw one rail in the Arid export). `blender_plus/src/stb_plus/build/barrier_parts.py` now sweeps three W-beams stacked edge to edge (`ARMCO_BEAMS`, about 0.93 m) and stands posts every 3 m (`ARMCO_POST_SPACING_M`). A tyre wall is a swept `sheet` facing (tyre material) in front of `TYRE_ROWS` (4) rows of stacks, 0.46 m apart, every other row shifted half a stack (a new `Phase` input of the placed group).

## Follow-ups

- The polished tyre wall's facing uses the tyre texture, not urethane sheet with bolts; a sheet material in the edges pack would fix that.
- Energy diffusion layers (PR 571) do not reach the polished export yet: the intermediate JSON has no `layers` or ad fields (needs a schema bump, new red and grey pack materials, and a Blender part). Own slice.

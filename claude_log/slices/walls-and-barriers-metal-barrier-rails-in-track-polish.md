# Walls and barriers: metal barrier rails in Track Polish (T-022)

**Done when:** The Track Polish (Blender) export builds the metal barrier as three stacked ribbed rails on posts every 10 ft, like the editor

**Status:** merged (this PR)

## What exists now

Track Polish (the Blender stage) builds barriers itself, not from the editor's textures, so PR 566's look never reached a polished export (Matt saw one rail in the Arid export). `blender_plus/src/stb_plus/build/barrier_parts.py` now sweeps three W-beams stacked edge to edge (`ARMCO_BEAMS`, about 0.93 m) and stands posts every 3 m (`ARMCO_POST_SPACING_M`).

## Follow-ups

- The polished export's tyre wall is still one row of single stacks (`TYRE_STACK`), not four rows of staggered stacks faced with sheet. Needs its own slice (the placed group has no row offset).

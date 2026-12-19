# Terrain: hills cast shadows in AC

**Done when:** Exported terrain meshes are flagged to cast shadows, so at low sun a hill blocks the sun from objects behind it (Matt confirms in AC).

**Status:** merged (PR pending number); awaiting Matt's AC check

## What exists now

AC only shadows from meshes flagged to cast. The `polish_terrain` sectors were flagged off, so at low sun trees on a ridge threw shadows across the ground in front of the hill. `blender_plus/src/stb_plus/build/kn5_terrain.py` now sets `TERRAIN_CASTS_SHADOWS = True`. Road, runoff and the Rust-side ground meshes are unchanged.

## Follow-ups

- Matt to check in AC at low sun (also for shadow acne on the terrain; if seen, tune or flag only hill sectors).
- The Rust `make_mesh` ground (no Blender stage) still casts nothing; change if that path needs it.

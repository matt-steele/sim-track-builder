# Terrain: hills cast shadows in AC

**Done when:** Exported terrain meshes are flagged to cast shadows, so at low sun a hill blocks the sun from objects behind it (Matt confirms in AC).

**Status:** merged (PRs #519, this one); awaiting Matt's AC check

## What exists now

AC only shadows from meshes flagged to cast. The `polish_terrain` sectors were flagged off, so at low sun trees on a ridge threw shadows across the ground in front of the hill. `blender_plus/src/stb_plus/build/kn5_terrain.py` now sets `TERRAIN_CASTS_SHADOWS = True`. Road, runoff and the Rust-side ground meshes are unchanged.

## Follow-ups

- Matt to check in AC at low sun (also for shadow acne on the terrain; if seen, tune or flag only hill sectors).
- The Rust `make_mesh` ground (no Blender stage) still casts nothing; change if that path needs it.

## Second fix

PR #519 only flagged `polish_terrain`, which covers ground beyond the editor's areas. Matt's retest still showed shadows through the hill: the hill is the land and grass-area meshes from the Rust scene (`stb-core/src/scene/area.rs`), still flagged off. They now cast (`LAND_CASTS_SHADOWS`); asphalt, gravel and sand areas, grass bands, road and kerbs are unchanged.

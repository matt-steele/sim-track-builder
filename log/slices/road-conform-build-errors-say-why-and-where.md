# Road conform: build errors say why and where the road missed

**Done when:** a build that fails the road conform reports each stretch of missed vertices with its cause (no surface in plan, or a surface more than `LEVEL_REACH_M` away in height), its distance range along the lap, its side, the worst height gap and a location, in both `stb-plus export` and the .blend build report; Cholla r2 still passes with nothing listed.

**Tickets:** T-78 (reviewer note on #68). T-75 is the next slice in this thread.

**Stack:** one PR on `main`.

## Status

- `build.conform_misses`: `nearest_gaps` (no level reach), `miss_stretches` (runs of consecutive rows per cause, at most 20 listed), `describe` (one sentence per stretch), `stretch_dict`.
- `ConformReport` gains `level_misses`, `level_gap_max_m`, `stretches`, a `problems` property and `summary()`. `stb-plus export` prints `summary()` as its `conform` block; the .blend report adds `problems`.
- A missed edge vertex with nothing under it is probed again `EDGE_REACH_M` inward, where its pull-in search ended; road there means it missed by height, so a drifted stretch reads as one cause, not three.
- Check on Cholla r2 with the design heights raised 3 m from s 1200 to 1260 m: one line, "road misses the physics at s 1200.98 to 1259.48 m, across the road: 850 vertices are more than 2 m from any surface in height, worst 3.42 m at (328.86, 63.52, 232.08); the design height drifts from the physics", plus the quad-centre gap line. Unchanged Cholla: passes, no problems.

## Not in this slice

- Kerb fit misses (`KerbReport.misses`) still have only a count; the same stretches could be added there.

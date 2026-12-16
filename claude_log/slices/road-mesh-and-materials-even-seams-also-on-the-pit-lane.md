# Road mesh and materials: even seams, also on the pit lane (T-237 T-238)

**Done when:** On a circuit the pavement seams are evenly spaced all the way round, including across the start line, and the pit lane has seams running square across it too

**Status:** in progress (PR 1/1 open)

## What exists now

- **T-237, even round the lap**: seams were placed on a fixed 24 m grid from the start line, so the last gap before the line was whatever was left (anything from 0 to 24 m, plus jitter). `wear::SeamPlan::closed(length)` rounds the lap to a whole number of seams, stretches the spacing to fit, and wraps the index (so seam n is seam 0 a lap on, with the same nudge). The jitter is now a share of the spacing (`SEAM_JITTER_SHARE`, 0.25, the old 6 m of 24 m). Open roads use `SeamPlan::open()` (24 m from the start, no wrap).
- **T-238, pit lane seams**: `TextureLayout::pit_m` is the lane's length; `road_wear_with` passes a `PitRun` (offset and length) to `paint_wear`, which paints the lane's own pieces with `SeamPlan::open()` measured from the lane's start. Export and the 3D preview share this path. The lane is painted only in pieces that have a column of their own (a lap past 40 km reuses columns, as before). No pit geometry code was touched.
- Still square to the edge by construction (rows along the road, columns across it).

## Follow-ups

- A lane's seams are the same stretched grid as an open road, not tied to the main road's seams.
- Look and spacing to be judged by Matt on screen and in AC.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.

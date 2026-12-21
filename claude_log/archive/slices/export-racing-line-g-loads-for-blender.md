# Export: racing-line g-loads for Blender

**Done when:** The Blender packet's contract JSON carries the racing line's speed, lateral g and longitudinal g as compact parallel arrays (schema 0.1.4 racingLine) that validate against the published schema.

**Status:** in review (one PR)

## What exists now

- `racingLine` (schema 0.1.4, additive) in the Blender contract JSON: `closed`, `count`, `spacingM`,
  `gravityMs2`, flat `positionsM` (x,y,z), `speedMs`, `lateralG` (+ towards the centreline `side`),
  `longitudinalG` (+ accelerating, - braking). Points are evenly spaced, so there is no `s` per point.
- Code: `export/intermediate/racing_line.rs`; loads come from `wear::point_loads` on the AI points the
  export writes; `ExportDetail` now keeps the `ai_line`.

## Follow-ups

- Blender side can read the arrays directly (numpy); a binary sidecar was not needed at about 3 numbers per 5 m.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.

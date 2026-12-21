# Track layout: corner radius down to one foot

**Done when:** A corner's radius slider reaches a one foot inside edge, and saves made before keep their geometry

**Status:** merged (PR #459)

## What exists now

The radius slider now runs from a one foot inside edge (half the width plus 0.3048 m) to the fast end.
Saved `tightness` 0 to 1 is unchanged; values above 1 reach the tighter corners. Code: `layout/defaults.rs`
(`MIN_INSIDE_EDGE_RADIUS_M`, `tightest_radius`) and the fold limit in `layout/limits.rs`. The radius slider step
is now 0.05 m so its steps stay tidy from the odd minimum.

## Follow-ups

- Corners up to the hairpin keep the old 1.5 half width fold limit, so the slider's effective radius jumps when dragged past the hairpin on roads over about 4 m wide. Unify later if Matt accepts the geometry change to saved hairpins.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.

Reviewer follow-up (not done): an inside kerb or verge wider than the inside-edge radius (default kerb 1.2 m, against 0.3048 m at the tightest corner) is offset past the centre of curvature and folds. `scene::kerb::outer_edges` does not clamp. Needs a ticket to clamp kerb and verge width to the inside radius.

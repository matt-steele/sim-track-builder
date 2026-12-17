# Drivable areas and verges: smooth area outlines (T-242)

**Done when:** an area outline and a curve-drawn area pass through their points with no visible step in direction or curvature at any point

**Status:** merged (PR #368)

## What exists now

- **Cause:** the boundary curve (`ground/curve.rs`) was a centripetal Catmull-Rom spline, smooth in direction only. Its curvature jumps at every point, so unevenly spaced points showed as steps (reference `area-outline-kinks.png`).
- **Fix:** `smooth_curve` (was `catmull_rom`) joins the points with quintic Hermite pieces whose position, direction and curvature match at each point (C2). It is still local: moving a point reshapes only the two segments beside it. One function serves area outlines (`outline.rs`), curve-drawn areas (`curve_shape.rs`), joins to other areas (`draw.rs`) and the land curve in the editor (`land_curve.rs`).
- **Tests:** `ground/curve/tests.rs`, including a check that curvature has no step at any knot.

## Follow-ups

- Repeated Simplify can still trim a point or two per run, since each run measures against the current outline (the C2 curve needs a third point per ramp end where Catmull-Rom needed two).

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.
- Reviewer nit: `CURVATURE_KEPT` is 1.0 today; it is a tuning knob (below 1 flattens curvature), not dead code. Simplify measures each run against the current outline, so repeated runs can drift; keeping the first reference would make it idempotent.

# Terrain: warn about pointed terrain points (T-215)

**Done when:** a terrain point with a radius under 100 m shows a warning in the Land terrain card (its list row and the inspector) that says the bump will be a pointed cone, and the limit comes from the core

**Status:** in progress (T-215)

## What exists now

- `stb_core::ground::POINTED_RADIUS_M` (100 m) and `TerrainPoint::is_pointed`. Radii down to
  `MIN_RADIUS_M` (10 m) are still allowed; the editor only warns.
- `LandPointView.pointed`, the `pointed` key of `TrackSession.land_points()` and
  `TrackSession.land_pointed_radius()` carry it to GDScript (no number copied there).
- The Land terrain card marks a pointed row "⚠ pointed"; the inspector shows a warning
  naming the limit under the Radius box while the radius is under it. Nothing is saved or exported differently.

## Follow-ups

- A new point still starts at the 40 m default radius, so it is flagged at once; raising the default is a separate choice (see DECISIONS).

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.

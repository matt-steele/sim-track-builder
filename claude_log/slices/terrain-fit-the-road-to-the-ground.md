# Terrain: fit the road to the ground (T-226, T-227, T-228, T-229, T-230)

**Done when:** On a hilly track, Fit to terrain places elevation markers so the road centre follows the ground within an editable band and grade, and the land holds the road's level for the Hold distance, then slopes over the Falloff to meet the terrain, with per-marker overrides, in the 3D preview and the export

**Status:** in progress (T-227 #341 open, T-228 next PR)

## What exists now

- **T-227, the fit core:** `stb-core::terrain_fit` (`fit_profile`, `limit_grade`,
  `select_markers`; engine-free, works on evenly spaced ground samples). `Document::fit_to_terrain`
  (`editor/elevation_fit.rs`) samples the natural ground along the centreline and replaces the
  `auto` elevation points; `Editor::fit_to_terrain` is one undo step. `ElevationPoint::auto` is
  saved only when true and cleared by any edit. Choices in `DECISIONS.md`.
- **T-228, hold and falloff:** `terrain::shape` (`SeamShape`, `ShapeProfile`); `SeamHit::shape`
  makes the blend hold, slope and stop exactly as the shape says. Export: `build_land_shaped` and
  `SeamIndex::with_shapes`; preview: `RoadSample::shape`, `TerrainSession::set_road_shaped`.
  Document: `landShape` (default, set by the first fit) and per-marker `holdM` / `falloffM`
  (`editor/land_shape.rs`, `Editor::land_shapes`).
- Still to come: T-229 the UI, T-230 fixture and over-grade report.

## Follow-ups

- Matt confirmed the hold follows the road's tangent (cross slope carried outward), done in #344.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.

# Terrain: fit the road to the ground (T-226, T-227, T-228, T-229, T-230)

**Done when:** On a hilly track, Fit to terrain places elevation markers so the road centre follows the ground within an editable band and grade, and the land holds the road's level for the Hold distance, then slopes over the Falloff to meet the terrain, with per-marker overrides, in the 3D preview and the export

**Status:** merged (T-227 #341, T-228 #344, T-229 #347, T-230 #350)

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
- **T-229, the UI:** the Land terrain card's **Fit to terrain** section (`godot/ui/terrain_fit.gd`:
  tolerance band, maximum grade, Hold, Falloff, "Replace my own points too", the button, and "Back
  to the plain falloff"); the old Falloff width box group is hidden once fitted. The Elevation
  card's `elevation_shape.gd` gives the selected point its own Hold and Falloff. Bridge:
  `terrain_fit_api.rs` (`fit_limits`, `land_shape`, `fit_to_terrain`, `set_elevation_shape`) over
  `session/terrain_fit.rs`.
- **T-230, report and CI:** `terrain_fit::steep_stretches` names where the fitted road is steeper
  than the validator's 20% (`FitOutcome::steep`; the card's status line says where and how steep);
  the fit does not flatten the road to hide them. `stb-validate/tests/golden_fit.rs` fits the
  imported-ground circuit, checks the road follows the ground, and exports and validates it
  (no `ground-gaps`), including a cliff (0/0) and the widest bench (90/90).

## Follow-ups

- Matt confirmed the hold follows the road's tangent (cross slope carried outward), done in #344.
- The gap fill between close roads, and seams of areas away from the road, still use the plain
  falloff settings and the nearest road's shape respectively; revisit if the look needs it.
- A supervised look at a real GeoTIFF export in the 3D preview (Matt).

- Optional review nits left: the 1% minimum grade in `terrain_fit.gd` is a literal (take it from `fit_limits()`); a steep stretch across the start line reports as two; "1 stretches are" plural; `replace_all` reports `manual` as 0; the fit's merge key lets two quick clicks be one undo step; export gives pit and run-off seams the nearest main-road shape.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.

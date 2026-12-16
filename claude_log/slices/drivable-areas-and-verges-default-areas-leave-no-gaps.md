# Drivable areas and verges: default areas leave no gaps (T-194)

**Done when:** Aurelia Cape and the Aurelia hillclimb, exported with their default drivable areas, pass stb-validate with no ground-gaps errors, and an export that fails validation reports failure instead of success

**Status:** in review (one PR, two commits)

## What exists now

- **The cause** was not the land's seam (the land already meets the outer edge of the union of areas). Where a gravel trap and the asphalt run-off in front of it leave the road together, their outer edges run side by side a few centimetres apart and swap which is outside. Each edge's heights come from its own knots, so at one place they differed by about 12 cm; the triangulation made a 3 cm wide sliver of land climbing that, which `ground-gaps` reports as a step. Cape: 2 gaps (6 cm); hillclimb: 15 gaps (19 cm).
- **The fix** is `stb-core::ground::snap` (`snap_rings`, called from `footprint::triangulate`): an outer-boundary vertex of a lower outline within `SNAP_M` (0.25 m) of a later outline's edge moves onto it and takes its height. Anchors and the seam along the road never move (`AreaOutline::outer_interior`).
- **Export reports failure** when its own validation fails: `stb-godot::session::check::validation_failure` runs the `stb-validate` built-in checks on the folder just written, and `ExportJob::run` returns the errors as the failure text (the folder stays on disk). The Export card already shows a failure as "Export failed at ...".
- **CI:** `aurelia-cape-circuit.stbtrack` and `aurelia-hillclimb.stbtrack` (the showcase saves, photo removed) are exported and validated by `scripts/validate-exports.sh` and `tests/golden_area_overlap.rs`.

## Follow-ups

- `stb-export` (the CLI) still prints "Wrote N files" whatever the validator says; CI runs `stb-validate` as its own step.
- Validation adds about 0.5 s to a large circuit's export (the build is about 0.6 s); it runs on the export thread, so the editor does not wait.

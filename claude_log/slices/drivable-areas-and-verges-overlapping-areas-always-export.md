# Drivable areas and verges: overlapping areas always export (T-143)

**Done when:** Laguna Seca, with the default areas overlapping three deep at the Andretti Hairpin, exports and validates with no change to the track

**Status:** in progress (PR 1/1 open)

## What exists now

- `stb-core::ground::pslg::planar_graph` turns every area outline into a planar
  straight-line graph before triangulation: crossings, T-junctions and overlapping
  edges become shared vertices (merged within `MERGE_M`, 0.1 mm), heights along the
  later outline's edge, so no two constraint edges cross.
- `ground::footprint::insert_rings` adds those edges with `add_constraint`, guarded by
  `can_add_constraint`; it no longer calls `spade`'s `add_constraint_and_split`, which
  panicked (cdt.rs:978) where several outlines crossed at nearly the same place.
- Regression: `footprint/t143_andretti_areas.json` (the three areas that crashed) in a
  unit test, and `crates/stb-validate/tests/fixtures/laguna-seca-circuit.stbtrack` (the
  usability-run track, pit lane and photo left out) in `scripts/validate-exports.sh`.

## Follow-ups

- The same track with its pit lane left 4 ground gaps of about 5 cm where the pit
  road meets the main road; fixed in "Pit lane: meets the road with no step" (T-144),
  which adds the pit lane back into the Laguna fixture.
- The land's seam constraints (`ground::land`) still use `add_constraint_and_split`.
  Laguna does not trip it; move them onto `planar_graph` if one ever does.

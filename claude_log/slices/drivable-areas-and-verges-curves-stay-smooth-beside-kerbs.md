# Drivable areas and verges: curves stay smooth beside kerbs (T-242)

**Done when:** an area's outline beside a kerb is as smooth as beside a bare road (no step in turning at a kerb's start, taper or end)

**Status:** merged (this PR): write "merged" in the slice's last PR, so no docs PR follows the merge

## What exists now

- **Cause:** T-242 made the boundary curve C2, but `outline.rs` then moved every sample out by the width of the kerb beside it (`past_kerbs.rs`). A kerb tapers over about 2 m, so a boundary 20 to 30 m from the road jogged 1.2 m over 2 m: steps of 0.5 to 1.1 rad in the turning angle on Laguna Seca (0.1 with the kerbs left out).
- **Fix:** the kerb's hold fades with distance from the bare road edge (`kerb_share`, `distance_from_edge`, `out_from_distance` in `past_kerbs.rs`; full beside the road, none from `KERB_FADE_M` = 6 m). `Edge::point` (seam, anchors, handles, `knots`) and `locate_past_kerbs` use the same rule so handles stay on the curve.
- **Tests:** `past_kerbs/tests.rs`, `outline/tests.rs` (`a_kerb_starting_beside_the_area_does_not_bend_its_boundary`), `outline/edge_tests.rs`, `place/tests.rs`.
- **For the curve-points work on walls and edges:** `smooth_curve` is unchanged; never apply a kerb-like shift per sample far from the road.

## Follow-ups

- The C2 curve itself can still swing in curvature (one way, back, then on) between knots a few metres apart beside much longer segments (Laguna Seca `a1`: curvature +0.3 to -0.16 between knots 5.7 m apart). A local fix (shape-preserving curvature at knots) is open; a global cubic spline was tried and bows hairpin legs by about 5 m.

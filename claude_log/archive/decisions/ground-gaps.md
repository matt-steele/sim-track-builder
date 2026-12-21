# Ground gaps on long areas (T-088)

Reversible choices for the T-088 fix, for Matt's review. Kept in its own file so parallel threads don't conflict.

Done when: a 690 m drivable area on a straight exports with no `ground-gaps` errors, a fixture of it is exported and validated in CI, and every other fixture still passes.

## What was wrong (2026-12-15)

Found during T-029 ([`fast-rebuild.md`](fast-rebuild.md)): stretching the large circuit's grass verge to 690 m gave 180 `ground-gaps` errors of up to 0.84 m.

- The verge's seam runs along a straight road edge, and that edge is on the outside of the areas' triangulation (nothing lies beyond it). Its vertices are on one line up to float rounding, and the triangulation joined some of them into **flat slivers** (three seam vertices, up to 90 m apart, on the line).
- `classify` keeps a triangle when its centre is inside an outline. A flat sliver's centre lies on the seam itself, so rounding decided, and 429 slivers were kept.
- A kept sliver made the seam edges look shared, so the seam vertices were **not fixed** at the road's height. The slivers' cotangent weights reached 1e30, the solve's relative stop test passed after one step, and the inside kept its starting guess. Next to the road the verge rose up to 3.4 m in a metre, which the validator saw as steps at the road edge.
- The same thing happened, more mildly, on the existing large circuit fixture (weights up to 8e16): its exported areas had a 3.5 m bump inside the runoff by the first corner. It was inside an area, not at an open edge, so `ground-gaps` couldn't see it. That fixture's area heights change with this fix (2,409 vertices); every other fixture and preset exports byte-identical.

## Choices

- **Leave flat triangles out of the area mesh** (`ground::is_flat_triangle`, used by `footprint::classify`). A triangle is flat when its doubled area is at most `FLAT_TRIANGLE_SHAPE` (1e-9) times its longest side squared, about the sine of its sharpest angle. It covers no ground, so dropping it removes nothing: the regression test checks the mesh still covers the outline's exact area. 1e-9 is far below any real sliver (the verge's sharpest real triangles, where the boundary leaves the road, are about 0.04) and far above float noise (about 1e-16). Alternatives: classify by flood fill across non-constraint edges (correct by construction, but a larger rewrite of how layers are found), or always fix outline vertices on the road edge (breaks the "only the outside of the union is fixed" rule for overlapping layers). Reverse: the `is_flat_triangle` check in `classify`.
- **The land mesh is left as it is.** Its centre test has the same theoretical weakness for triangles with only seam corners, but its seams are never on the outside of its triangulation (the land reaches 100 m past them), and a test with a straight, float-nudged road found no slivers. Adding the check there changed no export. Revisit if a land gap ever shows up.
- **The solver's stop test is unchanged.** With slivers gone the weights stay under about 700 and the solve takes about 140 steps. A stop test in metres (largest height change) would catch a future bad matrix, but it changes every area export slightly for no current gain. Logged as a possible follow-up.
- **One PR, two commits**, not a two-PR stack: this session may push only its own branch. Commit 1 is the fix and its unit tests; commit 2 is the fixture, the CI export and these notes.
- **New fixture `long-verge-circuit.stbtrack`**: the large circuit with the "Grass verge" running from 20% to 80% of the fourth straight (690 m) and renamed "Long grass verge". `scripts/validate-exports.sh` exports and validates it, and the golden test `a_long_drivable_area_on_a_straight_meets_the_road_with_no_gaps` does the same in `cargo test`. Without the fix, both fail with the original 180 gaps. The timing fixture (`large-circuit.stbtrack`) is unchanged; the timed export measured 647 ms here.

## Seen, not changed

- Where two areas share a curved stretch of road edge (the large circuit's gravel trap under its asphalt runoff), one area's seam vertices can sit a hair inside the other's chord of the curve, so they are not on the outside and the solve sets them (97 such vertices on the long verge circuit, at most 1.4 cm off the road). This is under the 5 cm `ground-gaps` tolerance and was the same before.

# Drivable areas and verges: no gap beside a raised road (T-249)

**Done when:** Cholla Ridge as saved, with its verge band, exports with no ground-gaps errors (CI fixture included)

**Status:** in progress (PR open)

## What exists now

- **The cause** (corrects the T-221 follow-up, which blamed the deck's tie): Cholla Ridge's verge band "Grass 1" has its outer edge 0.2 to 0.7 m from the pit lane's raised ramp, 1 m above it. The areas' snap (T-194, `ground/snap.rs`) pulled only vertices within 0.25 m onto the lane edge, so one vertex moved and its neighbour 0.28 m off did not. The land strip between the lane edge and the band fell 1.06 m in 0.28 m: 73 degrees, too steep for the check's 2 cm probe and too gentle to be a wall (7 cm gap at x 152.7, z -226.4).
- **The fix**: the snap reach grows with the height step to the edge, `reach_for(step) = clamp(step / MAX_STRIP_SLOPE (2.0), SNAP_M, SNAP_MAX_M (1 m))`, so the strip left beside an edge is never steeper than the check tolerates (2.5). The land used the unsnapped outlines for its holes, which was harmless for 0.25 m moves but left land under the band for bigger ones, so `ground::snapped_outlines` (`cluster.rs`) gives the land the outlines as the areas' mesh was built, and `Editor::with_land` uses it.
- **CI**: `cholla-verge-circuit.stbtrack` (the saved Cholla Ridge, photo removed) is exported by `scripts/validate-exports.sh` and by `tests/golden_pit_areas.rs` (failed before with the 7 cm gap).

## Follow-ups

- The check's probe still reads any land strip steeper than 2.5 beside a mesh's open edge as a gap, even when the vertices are shared. Only areas snap; two roads close beside each other at different heights are not covered.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.

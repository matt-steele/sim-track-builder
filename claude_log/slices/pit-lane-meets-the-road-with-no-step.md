# Pit lane: meets the road with no step (T-144, T-142)

**Done when:** Laguna Seca with its pit lane exports and validates with no ground gaps, with no change to the track

**Status:** in progress (PR 1/1 open)

## What exists now

- The pit lane is laid on a `pit::PitGround` (heights, and how far a point lies off
  the main road); the editor's `editor::export::main_road::MainRoad` is the main road
  held level with its edge beyond it. A plain height function is ground with no road.
- `pit::export::lane::fit` samples that ground on the profile's 25 columns across
  each lane sample: a banking between the edges plus the ground's own shape (the road's
  crown or camber, and its edge) as a `CrossProfile`, and the lane's clearance from
  the road.
- `pit::export::lane::lane_line` gives each frame that banking and shape, plus a share
  of the lane's own profile that grows from none where it touches the road to all of
  it `PROFILE_CLEARANCE_M` (3 m) clear, then rests its lower edge on the ground plus
  `PIT_LIFT_M`. Before, a lane was levelled from its centre's height alone, so an edge
  sank under the road's crown at a merge, or a crowned or cambered lane stood above
  the road's edge.
- Regression: `crates/stb-validate/tests/fixtures/laguna-seca-circuit.stbtrack` now
  carries its pit lane (flat); lane tests in `pit/export/lane/tests.rs` and
  `lane/fit/tests.rs`.

## Follow-ups

- With the Laguna pit lane set to "Camber right", 3 gaps of up to 6 cm remain at the
  lane's exit tip (was 33 gaps up to 13 cm), where the narrow tip's last frames fold
  over each other in plan. Flat, crowned and camber-left lanes validate clean (were
  0.05, 0.09 and 0.42 m worst).

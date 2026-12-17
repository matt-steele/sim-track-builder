# Pit lane: crossing warnings say where and how to fix (T-195 T-214)

**Done when:** A pit lane that crosses the track with too little room, or at a very shallow angle, warns with where on the lap, the room it has, a bridge height that fits and what to move

**Status:** in progress (1 PR)

## What exists now

- **T-195:** `PitWarning::NoRoomToCross` now carries `track_s` (distance round the lap to the
  crossing) and `fitting_clearance_m` (the bridge height whose ramps fit the room, when the
  allowed range reaches it). The message says where, the room against the need, the lower
  bridge to try, and to move the merge or blend points. `crossing_warnings` takes the track.
- **T-214:** `PitWarning::ShallowCrossing` when the lane meets the track under
  `MIN_CROSSING_ANGLE_DEG` (20 degrees), with the angle and place, steering to blend points
  that meet the track more squarely or the merge's Leave angle.
- Code: `pit/crossing/advice.rs` (`place_of`, `fitting_clearance_m`), `pit/crossing.rs`,
  `pit/shape.rs`. Nothing is saved; the pit card already lists warnings.
- Export is unchanged: a lane without room is still refused (the refusal text points at the warning).

## Follow-ups

- A map marker showing the crossing and its room (the message only gives distance round the lap).
- The warning gives no automatic fix; a solver that moves the merge or blend points is not built.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.

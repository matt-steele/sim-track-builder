# Pit lane: steer shallow pit exit crossing to a Leave angle (T-214)

**Done when:** A shallow pit crossing's warning names the smallest Leave angle that makes it at least 20 degrees, or says no Leave angle is enough

**Status:** merged (this PR): write "merged" in the slice's last PR, so no docs PR follows the merge

## What exists now

- `PitWarning::ShallowCrossing` now carries `steer_leave_deg`: the smallest Leave angle (0 to 30, 1 degree steps) that gives a crossing of at least `MIN_CROSSING_ANGLE_DEG`, found by rebuilding the lane and bisecting the 1 degree grid (a larger Leave only turns the crossing squarer). A trial with no crossing at that end counts as square; one that cannot be built counts as not square. The message ends "to N degrees", or "(no Leave angle is enough on its own)".
- Code: `pit/crossing/steer.rs`; `build_pit` is now `build_plain` plus `steer_shallow` (`pit/assemble.rs`). Nothing is saved.
- Cost (release, stadium fixture with a hopeless shallow exit, the worst case): `build_pit` 1.6 ms against 0.4 to 0.7 ms plain; a 1 degree linear search was 13.9 ms. The Cholla Ridge scenario is built by Python scripts and was not timed directly.
- The Cholla Ridge repro (1 in 100 blend settings exporting) is not changed: it still needs the user to follow the advice.

## Follow-ups

- Raising Leave cannot fix every lane (very small swings); an automatic blend-point mover is not built.

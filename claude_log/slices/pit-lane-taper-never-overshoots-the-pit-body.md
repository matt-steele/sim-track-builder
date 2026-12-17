# Pit lane: taper never overshoots the pit body (T-240 T-243)

**Done when:** Any pit entry or exit taper length exports with no ground-gaps errors: a taper longer than the run to the pit body is shortened to it and the lane warns which limit applied

**Status:** in progress (1 PR)

## What exists now

- **The cause (T-240):** an edge taper longer than the run from the merge to the pit body overshoots the body, so the lane doubles back and the export gets ground gaps (0.3 m on Cholla at an entry taper of 400 m; this was the follow-up noted by T-224). With every other taper length the gaps stay closed.
- **The fix (T-243):** `pit::taper_limit::clamped` holds each merge's `taperM` to the run along the track from the merge to the body's near end, less `MIN_BLEND_RUN_M` (20 m) for the blend. Nothing is saved differently: the saved value stays as typed and the build uses the shorter one (`ends::Parts::spec`), so the blend points editor and the export agree. A body that is not ahead of the merge is not clamped.
- **The message:** `PitWarning::TaperShortened` ("the pit entry taper was shortened from 400 m to 280 m: it cannot run past the pit body, so the run to the body limits it"), shown with the lane's other warnings.
- **Tests:** `pit/taper_limit/tests.rs`, `assemble/tests.rs`, `shape/tests.rs`, and `golden_pit_areas.rs::an_entry_taper_longer_than_the_run_is_held_to_it_and_leaves_no_gaps` (400 and 500 m on saved and flat Cholla; both gapped before).

## Follow-ups

- A pit exit that crosses the track on a bridge and has a taper of about 60 m or more still fails the export with "crosses the track without room for its ramps" (the existing error, now the only limit there, since the ramps need more room than the 20 m blend minimum).
- The preview shows the warning only where pit warnings already show; no new UI.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.

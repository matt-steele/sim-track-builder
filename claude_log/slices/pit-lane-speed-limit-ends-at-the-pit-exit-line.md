# Pit lane: speed limit ends at the pit exit line

**Done when:** In AC the pit limiter switches off where the limiter zone ends (the pit exit line), not at the exit merge point.

**Status:** in progress (one PR)

## What exists now

AC's player pit limiter follows the `IS_PITLANE` surface under the car, and the whole pit road was `PIT`, so the limit ran on to the exit merge. Now `PitScene::stretches` (`scene/pit.rs`) cuts the lane at the limiter zone (frame indices from `pit::export::limiter_frames`): only the zone is `PIT`, the lane before and after it is `ROAD`. The AI speed cap already used the same zone. The Blender (Track Polish) stage reads the same mesh names from the kn5/intermediate, so both exports change together. Choice: [`decisions/pit-lane-limiter-ends-at-exit-line.md`](../decisions/pit-lane-limiter-ends-at-exit-line.md).

## Follow-ups

- Supervised AC check (queued for Matt's AC test window): drive out of a pit lane; the limiter must switch off at the end of the limiter zone (default 10 m past the body), and switch on at its start. Also check a reversed track.
- If a lane's zone starts later than the entry merge, the limiter now starts there too (before, it began at the merge).

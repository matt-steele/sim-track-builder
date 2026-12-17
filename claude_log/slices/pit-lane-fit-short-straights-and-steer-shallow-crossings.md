# Pit lane: fit short straights and steer shallow crossings (T-195 T-214 T-263)

**Done when:** A new pit lane on a preset straight of 60 m or less fits its box count, tapers and blends to the room, and a shallow crossing's warning names the angle to steer to

**Status:** in review (PR 1/1)

## What exists now

- T-195 and T-214's warnings (where, room, bridge height, what to move) merged earlier in #417. This slice makes the shallow-crossing warning name the angle to steer to (`MIN_CROSSING_ANGLE_DEG`, 20).
- T-263: `pit/fitted/squeeze.rs`. When a straight cannot hold the gentle blends and the default boxes, `PitLaneSpec::fitted` squeezes the lane: edge tapers go, the gap to the road narrows (down to 1 m), flare and area taper are held to half a blend, the blends take the tightest bend that does not warn, and the box count and first-box distance fit the body left. A straight that holds not even a 6 m body keeps the element-only default. Tested down to the 48 m preset with no warnings.

## Follow-ups

- Boxes are now trimmed to the body on every straight (review sweep, 142 to 249 m used to warn BoxesDontFit).

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.

# Reversing a track with a pit lane (slice I, B-06, T-081)

**Done when:** "Reverse direction" works on a track that has a pit lane; the lane stays where it is on the ground (the entry becomes the exit and the other way round), and the export of the reversed track passes `stb-validate`.

## What the user sees

- The Track card's "Reverse direction" button (and the command palette entry) no longer refuses. The map shows the same road and the same pit lane; the arrows point the other way, the pit entry is now where the exit was, and the pit boxes are numbered from the other end.
- One undo step puts everything back.
- A lane that cannot be turned round (its far end would be more than 500 m from the track) is refused with a sentence that says why and what to do; nothing changes.
- Nothing new to learn: no new controls, no dialog.

## What flips

The pit lane is described relative to the road and to the driving direction, so reversing is a change of description, not of geometry. Everything below keeps its place on the ground.

| Part | Becomes |
|---|---|
| Entry and exit merges | Swap. Each keeps its element and counts its fraction from the element's other end; its side (left or right of the driver) flips. Width, taper, flare, leave angle and area taper are the same. |
| Merge area offset | Sign flips (it is measured to the driver's left). |
| Blend control points | Read from the other end: `along` becomes `1 - along`, the sideways push flips sign. The curve (a Hermite S with Catmull-Rom points) is the same curve walked backwards. |
| Body elements | Reversed order, each mirrored with the main track's `reversed_element` (corners turn the other way, width changes invert). |
| Body anchor | The old body's far end: its nearest point on the track gives the new element and fraction, the side (flipped), the gap (offset minus the track's and the first element's half widths) and the turn (the old end heading against the track heading, unchanged by a half turn of both). |
| Pit boxes | Counted from the other end: the old last box becomes the first. Side flips. Only boxes that fit are kept, so the count becomes the number that fit. |
| Speed limit zone | The two ends swap and change sign (start was measured from the body's start, end from its end). Speed is unchanged. |
| Cross-section | A camber left becomes a camber right. Flat and crowned are unchanged. |
| Markings | Unchanged: the hot lane is measured from the track-side edge and the boxes' outlines follow the boxes. |
| Grid, `ai/pit_lane.ai`, pit boxes dummies, `AC_PIT_n` order, export | Built from the reversed layout and lane as before, so they follow. |

## Where it lives

- `stb-core::pit::reverse`: `reversed_pit(spec, ids, track)` turns a lane round. It needs the layout as it is before reversing (to find the old body's end).
- `stb-core::editor::reverse`: `Editor::reverse_direction` calls it before the elements reverse, and the pit lane goes into the same undo step. The old refusal is gone.
- `ProfilePreset::mirrored` for the camber; `HEADING_RANGE_DEG` widened to -180..180 (see decisions).
- No Godot change: the button and the command already call `reverse_direction`; the session shows the refusal text if there is one.

## Checks

- Unit tests for every new function.
- A built lane and its reversal are the same road: sample points, widths, boxes (reversed order, opposite headings) and the limiter's stretch agree within a millimetre for a lane with a body corner, blend points, offsets, leave angle, camber and an uneven limiter.
- Reversing twice gives back every setting; one undo per reversal.
- `crates/stb-validate/tests/golden_reverse_pit.rs` exports both directions through the editor, validates both, and checks the pit boxes stand in the same places in opposite order.

## Not in this slice

- A supervised AC check that cars use a reversed pit lane (Matt's AC window).
- A lane that crosses the track (needs elevation) is still not exportable, reversed or not; reversing keeps its warning.

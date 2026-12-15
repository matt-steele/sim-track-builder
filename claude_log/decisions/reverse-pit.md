# Reversing a track with a pit lane (slice I, B-06, T-081)

Choices made on 2026-12-15 while building the slice, for Matt's review. Design: [`designs/reverse-pit.md`](../designs/reverse-pit.md).

Slice "done when": "Reverse direction" works on a track with a pit lane, the lane keeps its place on the ground (entry and exit swap), and the export of the reversed track passes `stb-validate`.

| Date | Choice | Alternatives | Why |
|---|---|---|---|
| 2026-12-15 | Reversing turns the pit lane round automatically; no "Reverse and rebuild the pit lane" prompt. | Ask first (the report's interim idea); keep refusing. | The turn is exact and undoable, so a prompt adds a click for nothing. Reverse: re-add the refusal in `Editor::reverse_direction`. |
| 2026-12-15 | The body's new anchor is found from the old body's far end (nearest track point, offset and heading) and stored in the existing anchor fields. | A second anchor kind that holds a plan pose; anchoring the lane from its far end in the saved format. | No save-format change, and files from before stay valid. The anchor is as exact as the track's sampling (about a millimetre in tests); the numbers are rounded to a micrometre so two reversals give back the original. |
| 2026-12-15 | The body's heading range widens from -90..90 to -180..180 degrees. | Keep the range and refuse lanes whose far end turns past 90°. | A body with a corner can end turned more than 90° from the track, and reversing starts it there. A lane that doubles back is legal; the limit only guarded against typing nonsense. Reverse: `HEADING_RANGE_DEG` in `pit/check.rs`. |
| 2026-12-15 | Only the boxes that fit are carried over, so a lane asking for more boxes than fit reverses with the number that fit. | Keep the asked-for count and place them from the other end (a different set of boxes). | The same cars stand in the same places in both directions; the "N of M fit" warning is gone because the count is now honest. |
| 2026-12-15 | A reversal that would put the anchor past 500 m from the track is refused with the reason, and the document is unchanged. | Clamp the gap (moves the lane). | Moving a lane silently is worse than a clear refusal. |
| 2026-12-15 | Camber left and right swap on a reversed lane; flat and crowned stay. | Leave the camber alone. | A camber falls to a side of the driver, so the same slope reads as the other side. |
| 2026-12-15 | A camber on a pit lane still fails `ground-gaps` in the validator (not caused by reversing; found while writing the golden test), so the golden test leaves it out and a unit test covers the camber swap. | Fix the lane's edge height now. | Out of this slice's scope; noted as a follow-up. |

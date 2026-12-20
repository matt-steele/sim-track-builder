# Pit lane: two columns of pit boxes (T-281)

**Done when:** a pit lane can have two columns numbered by row, P1 can sit in the left or right column, and the export passes stb-validate with AC_PIT_n in that order

**Status:** merged (PR #536): T-281 is slice 2 of 3 of the pit box layout pitch; T-282 stagger follows

## What exists now

- `boxes.columns` (saved only when above 1; Pit lane card "Columns of boxes", 1 to `ACTIVE_COLUMNS`, now 2) sets how many columns the lane holds. `MAX_COLUMNS` and `COLUMN_SHARES` in `pit/box_layout.rs` are unchanged, so a third column needs one more share and a higher `ACTIVE_COLUMNS`.
- Numbering: P1 is the row nearest the pit exit, then each row back towards the entry; within a row the P1 column comes first. `place_boxes` (`pit/build.rs`) does it, so the map, paint, `AC_PIT_n` (names count from the exit), the camera path markers and the reverse all follow. Existing single-column exports renumber (same places, other order).
- Columns sit exactly halfway between the lane's centre and each side's edge (`COLUMN_SHARES` 0.5 and -0.5). `Garage side` is now the P1 column's side (card label "Garage side (P1 column)"). Box outlines are painted at each box's own column.
- `reverse` keeps columns and swaps sides; a part-filled row ends up at the other end of the lane. Boxes beside the grid (no pit lane) are untouched.
- Tests: `golden_reverse_pit` exports a two-column lane and checks it validates with the boxes numbered by row.

## Follow-ups

- Two columns need box width + 1 m <= the narrowest body width / 2 (`PitError::BoxesTooWide`, `column_pitch_m`); a saved lane that breaks it opens with narrower boxes (`migrate_box_size`), never dropped.
- The second column takes the non-garage half of the lane by Matt's rule (centre line halfway to each edge, so both sit at 0.5 of the half width); the AI pit line (`ai/pit_lane.ai`) and the hot lane line still run on the lane centre and the garage side, so cars drive between the columns. Whether the AI should drive to its own column is open for T-282.
- T-282 stagger. The hot lane and secondary lane lines still run on the garage side only.

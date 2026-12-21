# Pit lane: box size drives layout (T-280)

**Done when:** box length and width change the map rectangles and outlines, overlap is refused with a sentence, and a default track exports unchanged

**Status:** in progress (T-280, slice 1 of 3; T-281 columns and P1 column, T-282 stagger follow)

## What exists now

- The pit boxes' length and width (saved as `markings.boxLengthM` and `boxWidthM`, defaults 6.0 and 3.5) now size the box on the map (`box_rects` in the pit view) and its painted outline, and the Pit lane card shows them with the boxes: Box length (3 to 15 m), Box width (2 to 8 m), Row spacing (front to front).
- `check` refuses a lane whose row spacing is under box length + `MIN_BOX_GAP_M` (1 m): `PitError::BoxesOverlap`, one sentence for the card.
- `crates/stb-core/src/pit/box_layout.rs`: `row_of`, `column_of`, `boxes_in_rows`, `column_share`, `COLUMN_SHARES`, `MAX_COLUMNS` (2) and `ACTIVE_COLUMNS` (1, until T-281). `place_boxes` uses them, so two columns, the P1 column and stagger slot in without changing callers. A default track exports unchanged (the single column keeps today's 0.5 share).

## Follow-ups

- T-281: second column, P1 column, P1 nearest the exit (renumbers `AC_PIT_n`). T-282: stagger.
- Row spacing's range is still 4 to 50 m (the pitch said up to 30 m): tightening it could refuse saved tracks.

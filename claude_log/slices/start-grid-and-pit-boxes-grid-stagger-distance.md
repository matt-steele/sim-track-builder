# Start, grid and pit boxes: grid stagger distance (T-282)

**Done when:** The starting grid has a stagger distance setting (0 up to half the row spacing) that drops the even-numbered column back by that distance; fit check, map and AC export agree; a default grid exports and draws unchanged

**Status:** in review (one PR)

## What exists now

- Saved setting `staggerM` (default 4 m; 0 up to half the row spacing, `grid/design.rs`). `GridShape::slot_offset` (`grid/place.rs`) drops every second column back by it when the rows are staggered, so the map, the fit check and the AC export all read the same number.
- Over half the row spacing is refused with a sentence (`grid/sizes.rs`); the Grid card has a "Stagger (second column back)" slider (`editor/grid_fields.rs`).
- A save without `staggerM` reads as the drop it drew before (`legacy_stagger_m`), so old files and the default grid export unchanged.

## Follow-ups

- With three columns only the second drops back now (before, the third dropped twice as far).

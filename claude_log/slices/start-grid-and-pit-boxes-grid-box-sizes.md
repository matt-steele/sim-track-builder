# Start, grid and pit boxes: grid box sizes (T-281)

**Done when:** Grid slot length and width (and the beside-road pit box size) are saved, editable on the Grid card and drawn from the saved sizes; a row spacing shorter than the slot length or a column gap narrower than the slot width is refused with a sentence; a default grid exports and draws unchanged (T-281)

**Status:** merged (PR to follow)

## What exists now

- Four saved grid settings, `slotLengthM`, `slotWidthM`, `boxLengthM`, `boxWidthM` (defaults 3, 2, 6, 3 m: the sizes the map drew before), in `crates/stb-core/src/grid/sizes.rs` with their limits. `GridShape::check_overlaps` refuses a slot longer than the row spacing, wider than the column gap (two or more columns), or a pit box longer than the box spacing, with a sentence (`GridError::Overlap`).
- The Grid card shows slot length and width; the pits group shows box length and width (`editor/grid_fields.rs`). Existing rows are only relabelled: "Row spacing (front to front)" and "P1 column".
- The start view carries `slot_size` and `box_size` (`Vector2(length, width)`); `godot/ui/start_painter.gd` draws from them instead of constants.
- Export is unchanged: sizes do not move any marker.

## Follow-ups

- Stagger distance is T-282, next. Pit-lane box size is separate work (closed pit branch `claude/project-thread-ffux70`, #532 stays).

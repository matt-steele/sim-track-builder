# Pit lane: placement and merges (T-154, T-155)

**Done when:** On the Laguna save, Add pit lane on the front straight gives a lane that fits its 12 boxes, with entry and exit on the lane's side and no crossing, the entry drags back past the lap start, and the export validates with no ground gaps

**Status:** merged (PRs #227, #229)

## What exists now

- "Add pit lane" (`Editor::add_pit_lane` → `Document::new_pit_lane`, `put_pit_lane`) builds
  `PitLaneSpec::fitted` (`stb-core::pit::fitted`): the straight run round the element
  (`straight_run`), a body that copies its kinks (`fitted::mirror::mirrored`), sized for the
  boxes, with entry and exit on the lane's side a taper plus a blend beyond it.
- Merges: a drag keeps the merge's side until the pointer is past the road's far edge
  (`stb-godot::session::pit::merge_side`); drags search a window that wraps round the start
  line (`Layout::position_near`); "Side of the track" moves merges and boxes with the body
  (`PitLaneSpec::with_body_side`, `pit/side.rs`); the inspector shows "Joins element N, M m
  along it" (`Session::pit_merge_place`, `pit_inspector.gd` `merge_hint`).
- Regression: `golden_pit.rs` adds a fresh lane to the Laguna fixture: 12 of 12 boxes, no pit
  warnings, entry before the lap start, export with no validator errors.

## Follow-ups

- The body copies the straight as it was when added; editing the main track later does not
  refit it (the user can remove and re-add, or edit the body elements).
- A supervised AC drive of a fitted lane on Laguna.

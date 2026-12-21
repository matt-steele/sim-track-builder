# Grid and pit box designer decisions

Reversible choices for the grid and pit box designer slice (T-023, SURF-4), for Matt's review. Kept in its own file so parallel threads don't conflict.

Done when: the Grid and pits card sets the grid's slot count, columns, row spacing, stagger, pole side and setback, plus the count, spacing and side of the pit boxes beside the road. Those settings save in `.stbtrack` with undo, show on the map, and go into the export, which passes `stb-validate`.

## Grid 1/3: the design, saving and export (2026-12-15)

- **One design per track, saved as `grid`** (`{ slots, boxes, columns, rowStyle, poleSide, rowGapM, columnGapM, setbackM, pitSide, pitSpacingM, pitOffsetM, pitFirstM }`), written only when it differs from the default, so older files and files that keep the default grid read and write exactly as before. A design that fails its checks stays in the file as an unknown field and the default is used. `stb-core::grid` holds the model and the placing maths; `editor::grid` the save field and edits.
- **The default design is the grid every export used before** (12 slots in two staggered columns 6 m apart, 8 m between cars in a column, pole on the left 8 m behind the line; 12 boxes 10 m right of the road edge, 8 m apart, the first 20 m past the line). Default exports are byte-identical to before (checked on a preset and the terrain circuit).
- **Shape settings and limits:** 1 to 3 columns (3 for oval-style grids); rows staggered or side by side (staggered moves each column back by an equal share of the row gap, so two columns give the usual half-gap stagger); gap in a column 5 to 30 m (at least a car length); gap between columns 2 to 8 m; pole 1 to 50 m behind the line; pole side left or right. Pit boxes: 1 to 24, side left or right, 4 to 30 m apart, 3 to 50 m outside the road edge, first box 0 to 300 m past the line. All limits are named constants in `grid/design.rs`, and the card reads them from the core (NFR-18).
- **Slots fill each row across from the pole side**: slot 0 is pole, slot 1 is beside (or staggered behind) it, and so on, so `AC_START_n` order is grid order. Alternative: fill each column first; nobody numbers a grid that way.
- **Counts still shrink to fit the straight**, slots and boxes together, as before (T-072); the design's counts are what is asked for. The export note ("fits N grid slots ...; 12 and 12 need a straight of X m") now uses the design's counts and shape. `BuiltTrack::marker_note` no longer takes the export spec.
- **With a pit lane the box settings here are not used**: the lane keeps its own box count, spacing and side (T-039). The card will say so.
- **Reversing the track leaves the design alone.** Pole side and pit side are about the driver's view at the start line, which moves when the track is reversed, so keeping "pole on the left" is the expected result. Alternative: flip both sides to keep things on the same side of the ground.
- **Undo:** each setting change is one step; a slider drag on one setting merges into one step. Grid edits skip the layout rebuild, like wall edits.
- **Not in this slice:** moving, adding or removing single slots and boxes, and renumbering them (the rest of T-023's description). That needs per-slot overrides on top of the design; proposed as its own slice.
- **New CI fixture `grid-circuit.stbtrack`**: the hilly terrain circuit with nine slots three abreast (side by side, pole right) and six boxes left of the road. `scripts/validate-exports.sh` exports and validates it, and the golden test `a_designed_grid_and_pit_boxes_export_and_validate` does the same in `cargo test`.
- **`SceneError` moved to `scene/error.rs`** because `scene/build.rs` was at the 250-line limit; it gained `BadGrid`. (The timing lines thread made the same move for the same reason; whichever merges second keeps one file.)

## Grid 2/3: the design in the app's extension (2026-12-15)

- **Two setting groups, `grid` and `pits`**, read with `grid_settings(group)` and set with `set_grid_setting(name, value)`, the same shape as the pit lane's `pit_settings` / `set_pit_setting`, so the card reuses the shared field rows. They live in `start_api.rs` beside the start view they change.
- **The start view now carries the pit boxes beside the road** (`boxes`, each `{at, forward}`), so the map can draw them; it is empty when a pit lane holds the boxes. `grid_pits_on_lane()` lets the card say why the box settings do nothing then.

## Grid 3/3: the Grid and pits card and the map (2026-12-15)

- **A Grid and pits card in the left column, after Racing line**, built from the extension's two setting groups with the shared field rows (sliders with typed values, choices as drop-downs). It has no edit mode: every change shows at once on the map. When a pit lane holds the boxes, a note says the box settings apply only without one. Alternative: put the settings in the inspector when the start line is clicked; the grid is a whole-track setting, like the other left-column cards.
- **The map draws the pit boxes beside the road** as light-blue car-sized bays (3 m by 6 m) at each `AC_PIT_n`, under the grid slots. They were not drawn before; with a pit lane, the lane's own drawing shows its boxes.
- **No new visual golden**: the existing editor shots do not show the start line, and all of them still pass. A screenshot of the card and map is in the project files (`grid/grid-and-pits-card.png`).

## Pit boxes beside the grid (T-074, 2026-12-15)

Done when: the first pit box can be set behind the start line, so the boxes sit beside the grid, a short straight then fits more slots, and the design saves, exports and passes `stb-validate`.

- **No new setting: `pitFirstM` may be negative** (limit `MIN_PIT_FIRST_M` = -150 m; the slider in the Grid and pits card reads it from the core). Alternative: a separate "beside the grid" switch or a "centre on the grid" button; a negative number says the same thing with one field and keeps saved files compatible (default files are unchanged).
- **The straight's reach is the further of the grid and the pits on each side**: behind = max(back of grid + hotlap gap, first box's distance behind the line); ahead = max(0, last box's distance past the line). So boxes beside the grid cost no room ahead, and a dozen slots with six boxes from -40 m need 64 m behind and none ahead.
- **Alternative not taken:** forbid boxes beside the grid unless the pit side differs from the pole side. They are on the road edge's outside, so they never overlap grid slots on either side.
- **New CI fixture `beside-grid-circuit.stbtrack`** (the terrain circuit, 12 slots, 6 boxes from -40 m); the golden test `pit_boxes_beside_the_grid_export_and_validate` and `scripts/validate-exports.sh` export and validate it. Not done: an AC check that cars find the boxes; box numbers still run in driving order, so with a negative start the first box is the rearmost.

## Single slots and boxes 1/3: per-marker nudges in the design (T-090, 2026-12-15)

Done when: a single grid slot or pit box can be moved, added or removed on the map, the rest renumber, and it saves, undoes and exports.

- **A move is a nudge from the designed place**, not an absolute position: `slotNudges` and `boxNudges` (`{alongM, lateralM}` per number, up to 24, along is the direction of travel). Alternative: absolute positions per slot. Nudges keep the design's rules working (changing the row gap still moves everything, the moved ones keep their offset) and keep the design `Copy` (fixed arrays, so the placing code needed no new plumbing).
- **Limits:** 40 m along, 20 m across (named constants); NaN is refused. Fields are written only when some nudge is set, so every existing save and default export is byte-identical.
- **Numbers follow list position.** Removing marker N moves the later ones up a number and carries their nudges with them; adding appends. `AC_START_n` and `AC_PIT_n` stay contiguous, as AC needs. At least one slot and one box stay.
- **The fit uses the moved places:** a box moved behind the line, or a slot moved ahead of it, widens the straight that side (`marker_extent`).

## Single slots and boxes 2/3: editing and the extension (T-090, 2026-12-15)

- **The map reports where, the editor works out the nudge.** `Editor::move_marker`, `add_marker_at`, `remove_marker` and `reset_marker` take a lap distance and a sideways offset (what `Layout::position_of` gives), and `grid_edit::nudge_for` turns that into the nudge from the design's own place, held to the nudge limits so a far drag stops at the furthest allowed spot. A box's sideways place is measured from the road edge at its new distance, as export places it.
- **Dragging one marker is one undo step** (merge key per marker); add, remove and reset are one step each. Like other grid edits they skip the layout rebuild.
- **Adding appends** as the last number, at the clicked place; removing renumbers (the last of a kind cannot be removed).
- **With a pit lane the boxes are not editable here** (the lane holds them); slots still are. Alternative: allow nudges anyway; they would have no effect, which would confuse.
- **Extension API:** `move_grid_marker`, `add_grid_marker`, `remove_grid_marker`, `reset_grid_marker`, each with a kind name `slot` or `box`; the start view's `slots` and `boxes` lists are in number order, so the list index is the marker number.

## Single slots and boxes 3/3: the map and the card (T-090, 2026-12-15)

- **Edit mode in the Grid and pits card**, like the Timing and Walls cards: an "Edit single slots and boxes" switch shows a handle on every slot (yellow ring) and every box (blue ring); drag to move, click to select (blue), "Add slot" / "Add box" then click the map, "Remove" or Delete, and "Put back" returns one to the design's place. Without the switch the map is as before. Alternative: always-on handles, which would grab clicks meant for the road.
- **`ui/grid_view.gd`** sits on top of the map view stack (`sector_view.gd`) and only reports picks, drags and taps; the card edits.
- **Selection** is one marker at a time and is cleared when anything else on the map is picked, as for the other cards. With a pit lane the box buttons are off.
- **New CI fixture `grid-nudge-circuit.stbtrack`**: the grid fixture with two slots and two boxes moved; `scripts/validate-exports.sh` and the golden test `single_slots_and_boxes_moved_by_hand_export_and_validate` export and validate it. The visual goldens did not change (checked with `scripts/visual-check.sh`).
- **Not done:** snapping markers to the grid's rows, dragging several at once, and editing a pit lane's own boxes (that is the pit lane card's job).

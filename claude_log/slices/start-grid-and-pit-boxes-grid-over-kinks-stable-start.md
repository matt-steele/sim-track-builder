# Start, grid and pit boxes: grid over kinks, stable start (T-156, T-157, T-158)

**Done when:** On the Laguna save the full 24-slot grid fits across the kinked front straight, the automatic start/finish stays on the same straight when the grid size changes, sector lines placed by Add automatic sectors move with the start, and the Timing card's buttons stay put after each action.

**Status:** merged (PRs #233, #234, #235)

## What exists now

- **Grid over kinks (T-156):** the start/finish straight is a run of straights and kinks of up to 10 degrees, 20 degrees in all (`stb-core/src/editor/runs.rs`, `start_run.rs`). The export's grid straightness check allows the same bend (`scene/validate.rs`, `GRID_MAX_BEND_DEG`). `startLineM` still counts from the chosen straight's plain straights, so old saves keep their line. With a pit lane the start straight only holds one beside-road box (`Editor::start_wanted`). Golden test: `crates/stb-validate/tests/golden_kinks.rs` (Laguna fits 24 of 24).
- **Stable automatic start (T-157):** with no straight chosen, a circuit's start goes on its longest run (`editor/start_auto.rs`), whatever the grid size; the heading search (`scene::fit_markers_at`) is only the fallback. Sector lines at their automatic places follow the timing line through edits (`editor/sector_follow.rs`, hooked into `Editor::apply_placed` and `apply_surface`).
- **Timing card buttons stay put (T-158):** sector rows clip to the card (`godot/ui/sector_panel.gd`), floating cards keep the scroll bar's room (`ui/shell/floating_card.gd`), and status labels reserve their line spacing (`ui/panel.gd`).

## Follow-ups

- Automatic placement still never wraps a run onto a longer one it can't see: it only knows element runs; a circuit with no straight elements long enough falls back to the old heading search, which can still move with the grid size.
- The kink limits (10 degrees each, 20 in all) are guesses calibrated on Laguna; confirm in a supervised AC drive that a grid over a kink spawns cleanly.

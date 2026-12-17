# Walls and barriers: show the road a dragged end follows (T-185)

**Done when:** While a wall end is dragged, the map highlights the stretch of road it follows and where the end sits on it.

**Status:** in review (1 PR)

## What exists now

- While a wall end is dragged, the map lights the centreline within the drag's reach (300 m either side, `DRAG_REACH_M`) in amber and rings where the end stands on it (`wall_view.gd` `_draw_follow`).
- The data comes from `Session::wall_follow` (`stb-godot/src/session/wall_follow.rs`), exposed as `TrackSession.wall_follow(handle)`; it holds an open road's window to its ends and wraps a circuit's over the start line. Nothing is saved.

## Follow-ups

- None.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.

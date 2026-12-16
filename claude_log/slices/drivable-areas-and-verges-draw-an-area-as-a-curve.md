# Drivable areas and verges: draw an area as a curve (T-223)

**Done when:** pick a surface, draw an open curve beside the track, click Make, and a closed area appears whose ends join the track edge or the outer edge of an existing area, with every point editable

**Status:** in progress (PRs 1/2 and 2/2 open)

## What exists now

- **Drawing an area as a curve (T-223):** the Drivable areas card has a "Draw area" menu (one item per surface). Clicks on the map draw an open curve (a yellow line with a dot per click); "Undo point" drops the last click, "Cancel" gives up, "Make" adds the area. Each end of the curve joins the nearest boundary: the track edge, or the outer edge of an existing area on the same side, whichever is nearer. Draw the closest area first, then the next one outside it: that is how layers are made (tarmac, then gravel).
- **No new save or export:** the result is an ordinary `RunoffArea`. Core: `Document::add_runoff_curve` (`editor/runoff_draw.rs`) with plain geometry helpers in `ground/draw.rs` (`thin_curve`, `nearest_sample`, `outer_edge`). An end that joins an area's outer edge adds a boundary point on that edge and anchors at the track edge beside it, and the new area is moved down the stack to sit under every area it joined, as the default areas do. An end that joins the track edge anchors at its click's place (the click itself stays a boundary point). A curve drawn against the driving direction is reversed (a circuit takes the shorter way round, as a band does).
- **Session and Godot:** `Session::add_runoff_curve_at` (`session/runoff_draw.rs`), `TrackSession.add_runoff_curve_at(surface, PackedVector2Array)`, `ui/runoff_curve_tool.gd` (the clicks), the panel's `Adding.CURVE` mode and `RunoffView.runoff_curve` (the preview line). Tests: `editor/runoff_draw/tests.rs`, `session/runoff_draw/tests.rs`, `test_runoff_curve_tool.gd`, `test_runoff_panel.gd`.

## Follow-ups

- A curve that crosses an existing area before joining it is accepted as long as the area builds; the join is to the nearest edge sample, not to where the line first crosses.
- Seeing the joins before Make (a preview of the closed area) was left out; undo is one step.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.

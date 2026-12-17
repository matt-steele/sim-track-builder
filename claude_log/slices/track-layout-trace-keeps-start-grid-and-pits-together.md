# Track layout: trace keeps start, grid and pits together (T-199)

**Done when:** After tracing a circuit that had a pit lane, the pit lane stands on the same straight as the automatic start line and grid

**Status:** merged (PR #372)

## What exists now

- Tracing used to drop the pit lane and put the automatic start line and grid on the new
  layout's longest run, so a showcase track ended with its pits and start apart (report
  item 6). Now `Editor::fit_trace` rebuilds a pit lane when the old layout had one:
  `editor/trace_pit.rs` stands a fresh fitted lane beside the longest straight of
  `auto_start_run`, in the same undo step as the trace (shared history key).
- `TraceReport::pit` (`PitOutcome`: None, Replaced, Dropped) adds a sentence to the message
  under the Trace card. Dropped means no straight could hold a lane.
- The old lane's settings are not carried over (they were fitted to the old road).

## Follow-ups

- A supervised check in the app (trace a photo of a circuit with a pit lane) is not done.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.

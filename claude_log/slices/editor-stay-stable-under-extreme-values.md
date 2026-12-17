# Editor: stay stable under extreme values

**Done when:** an element width outside the editor's range is refused instead of aborting the app

**Status:** in progress (stress-test findings: [`STRESS_FINDINGS.md`](../STRESS_FINDINGS.md))

## What exists now

`layout::check::validate` now refuses an element width outside `MIN_WIDTH_M..=MAX_WIDTH_M`
(the editor's own range). Before, a width such as 1e9 was accepted by `set_field` or a file,
and the next edit aborted the process with a multi-terabyte allocation (grass, areas and
default lengths read the raw width; only the road mesh clamped it).

## Follow-ups

- Other findings are listed in `STRESS_FINDINGS.md`.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.

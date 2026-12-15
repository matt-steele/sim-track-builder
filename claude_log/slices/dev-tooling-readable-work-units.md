# Dev tooling: readable work units

**Done when:** a person can read any slice, thread or PR title and know which part of the product it is about, and the tracker, the log and PR titles use the same words.

**Status:** merged (PR #194). Tracker backfill applied: Feature column, renamed slices, new legend.

## What exists now

- The scheme is in `claude_log/WORK_UNITS.md`: Milestone > Feature > Slice > PR, tickets attached to slices, with the table of earlier slice names.
- `claude_log/features.txt` is the fixed feature list. `scripts/slice.sh` (`features`, `check`, `new`) validates a slice name and creates its note; logic in `scripts/lib/slice.sh`, tests in `scripts/tests/test-slice.sh`.
- The tracker has a Feature column and slices renamed to match (applied by the tracker thread).

## Follow-ups

- Old PR titles and frozen status entries keep their earlier labels by design.

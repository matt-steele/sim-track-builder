# claude_log

A living handoff for Claude sessions (and humans) working on the Sim Track Builder.

## How to use it

The log is long, so do not read it top to bottom. From the repository root:

1. Run `scripts/context.sh <words about your task>` (for example `scripts/context.sh kerb T-020`). It prints the rules every task needs (goal, architecture, standards, process: the top of [`PROJECT_CONTEXT.md`](PROJECT_CONTEXT.md)), then only the status entries, slice notes, decisions and write-ups that mention your words. With no words it prints the rules and an index of every status entry.
2. For binary format work, read [`AC1_FORMAT_NOTES.md`](AC1_FORMAT_NOTES.md) (a repo copy of what we learned from the Mugello reference track).
3. `decisions/` holds reversible choices threads made on their own, for Matt to review: one file per slice (`scripts/slice.sh decision`), plus older per-feature write-ups. [`DECISIONS.md`](DECISIONS.md) is the frozen log from before 18 Dec.
4. `spikes/` holds spike write-ups (question, what was tried, verdict, follow-ups); `designs/` holds approved feature designs.
5. Standing threads keep their state in handoff notes in the project files so they can be cycled ([`threads/README.md`](threads/README.md) has the rules); read your role's note first.
6. Where the log and the code disagree, the code and the linked requirements doc win. Fix the log.

The commands for the repeated chores (running the CI gates, opening PRs, stack status, CI failures) are listed in the root [`CLAUDE.md`](../CLAUDE.md).

## How to keep it current

- **Work is named Milestone > Feature > Slice > PR** ([`WORK_UNITS.md`](WORK_UNITS.md)). A slice is `<Feature>: <outcome>`, with the feature from [`features.txt`](features.txt).
- **Each slice keeps its status in its own note**: `scripts/slice.sh new "<Feature>: <outcome>" "<done when>"` creates `slices/<slug>.md` from [`slices/TEMPLATE.md`](slices/TEMPLATE.md) in the slice's first PR and bring it to its final state in the last one. Do not add to the Status list or the Changelog in `PROJECT_CONTEXT.md`: they are frozen history, and one shared list meant slices running side by side kept conflicting.
- Reversible choices go in the slice's own `decisions/<slug>.md` (`scripts/slice.sh decision`), never in the frozen `DECISIONS.md`.
- Edit `PROJECT_CONTEXT.md` only when the goal, architecture, standards, process or a key link changes.
- Keep notes short and scannable: link to the source of truth instead of copying it.
- Generic, project-agnostic lessons go in the shared dev bible (`standards/DEV-STANDARDS.md` in the project files), not here.
- Never put secrets or personal data in this folder.

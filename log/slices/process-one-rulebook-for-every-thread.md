# Process: one rulebook for every thread

**Done when:** every operating rule is stated once, in docs/PROCESS.md or CLAUDE.md, and no doc, skill or note contradicts it

**Tickets:** none.

**Stack:** #137 (rulebook), 2/2 (reviewer note to state only).

## What changed

- `docs/PROCESS.md` rewritten as the operating rulebook: where each kind of rule lives and which wins, then Every thread, Model casting, Coordinator, Dev thread, Reviewer, Batch wrap-up, Tracking.
- `CLAUDE.md`: start here reads PROCESS.md and the dev bible by section (not five docs); hard rules numbered 1 to 9; flow for a slice points to PROCESS.md.
- Skills name commands and point to PROCESS.md for rules; dev threads no longer told to deliver.
- `SCOPE-RULES.md`, `CONTEXT.md`, `BRIEF.md`, `log/threads/README.md` cut to their own content or marked historical; code cites "CLAUDE.md hard rule N".
- Conflicts found and how each was settled: `docs/decisions/process-one-rulebook-for-every-thread.md`.

## Status

## Next

- PR 2/2: `log/threads/reviewer.md` holds state only (cycle tables kept as the record); its standing and mandatory rules now live in PROCESS.md, Reviewer.
- Project instructions: a shorter text that points here was sent to Matt for approval (not in the repo).

# Thread handoff notes

Long-running threads carry a lot of context and get slower and costlier the longer they run. A standing thread (reviewer, requirements/tracker, standards, machine setup) therefore keeps its **state in a note here**, not in its own history, so it can be cycled: ended and replaced by a fresh thread that reads the note and carries on.

## Rules

- **One note per standing role, in the project files**: `threads/<role>.md` in the shared project folder (for example `threads/reviewer.md`), made from [`TEMPLATE.md`](TEMPLATE.md). Not in this repository (Matt, 18 Dec 2026): a note is state, so a PR per update only added delay, and notes hold thread ids that do not belong in a public repo. Keep a note to about 4 KB of current state; move old follow-ups into slice notes or the tracker. Dev and slice threads use the slice note in `../slices/` instead and are never reused.
- **Update the note as you work**, not at the end: a thread can be cut off at any time.
- **Cycle a standing thread when it is idle** and has handled about 15 PRs or tickets, or about 24 hours have passed. Never cycle mid-task. The new thread reads the note first, then the task; the old thread is resolved.
- **A code-review thread is done after it merges 15 PRs**: it finishes any review in progress, updates its note, says it is ready to cycle and closes; a fresh reviewer starts from the note.
- **Dev threads checkpoint instead of grinding**: when stuck or the context is heavy, write the state into the slice note, report, and end; a fresh thread resumes from the note.
- **Cross-thread messages are short and carry ids** (PR numbers, ticket ids, note paths), not retold history.
- **Resolve every finished thread**; standing threads are listed as standing in `PROJECT_CONTEXT.md`.
- Keep notes short and free of secrets.

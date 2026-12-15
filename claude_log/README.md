# claude_log

A living handoff for Claude sessions (and humans) working on the Sim Track Builder.

## How to use it

1. A new session reads [`PROJECT_CONTEXT.md`](PROJECT_CONTEXT.md) first. It covers the goal, decisions, standards, process and current status.
2. For binary format work, read [`AC1_FORMAT_NOTES.md`](AC1_FORMAT_NOTES.md) (a repo copy of what we learned from the Mugello reference track).
3. [`DECISIONS.md`](DECISIONS.md) lists reversible choices threads made on their own, for Matt to review. Add one line per decision.
4. `spikes/` holds spike write-ups (question, what was tried, verdict, follow-ups); `designs/` holds approved feature designs.
5. Where the log and the code disagree, the code and the linked requirements doc win. Fix the log.

## How to keep it current

- Any thread that changes a decision, the status, the process or a key link updates `PROJECT_CONTEXT.md` in the same PR (or a tiny docs PR) and adds a line to its **Changelog**.
- Keep it short and scannable: link to the source of truth instead of copying it.
- Update the **Status** section when a PR merges or the plan changes.
- Generic, project-agnostic lessons go in the shared `DEV-STANDARDS.md` (project files), not here.
- Never put secrets or personal data in this folder.

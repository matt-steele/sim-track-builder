# claude_log

A living handoff for Claude sessions (and humans) working on the Sim Track Builder.

## How to use it

The log is long, so do not read it top to bottom. From the repository root:

1. Run `scripts/context.sh <words about your task>` (for example `scripts/context.sh kerb T-020`). It prints the rules every task needs (goal, architecture, standards, process: the top of [`PROJECT_CONTEXT.md`](PROJECT_CONTEXT.md)), then only the status entries, decisions and notes that mention your words. With no words it prints the rules and an index of every status entry.
2. For binary format work, read [`AC1_FORMAT_NOTES.md`](AC1_FORMAT_NOTES.md) (a repo copy of what we learned from the Mugello reference track).
3. [`DECISIONS.md`](DECISIONS.md) lists reversible choices threads made on their own, for Matt to review. Add a dated section per slice (date, choice, alternatives, why); `decisions/` holds the longer per-feature write-ups.
4. `spikes/` holds spike write-ups (question, what was tried, verdict, follow-ups); `designs/` holds approved feature designs.
5. Where the log and the code disagree, the code and the linked requirements doc win. Fix the log.

The commands for the repeated chores (running the CI gates, opening PRs, stack status, CI failures) are listed in the root [`CLAUDE.md`](../CLAUDE.md).

## How to keep it current

- Any thread that changes a decision, the status, the process or a key link updates `PROJECT_CONTEXT.md` in the same PR (or a tiny docs PR) and adds a line to its **Changelog**.
- Keep it short and scannable: link to the source of truth instead of copying it.
- Update the **Status** section when a PR merges or the plan changes.
- Generic, project-agnostic lessons go in the shared `DEV-STANDARDS.md` (project files), not here.
- Never put secrets or personal data in this folder.

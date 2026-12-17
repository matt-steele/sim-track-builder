# How the project runs (threads, review, tracking)

Adapted from the Sim Track Builder project's standing rules; the dev bible's "Operating structure" section has the reasoning. Replace role names and ids when the new project's threads exist.

## Threads
- **One dev thread per feature slice**, ending in a small PR stack. Every slice starts with a one-line "done when", stated in the thread and at the top of the first PR. When the stack merges: update the log, wrap up, resolve. The next slice starts in a fresh thread. Never reuse a dev thread for a second slice; a long one writes a checkpoint in its slice note and asks for a continuation.
- **Standing threads persist as roles, not sessions:** code reviewer, requirements/tracker, standards (dev bible and log), machine setup. Each keeps a short handoff note in `log/threads/<role>.md`: purpose, standing rules, open items, queue, last processed PR or ticket.
- **Concurrency:** up to 5 dev slices at once, only when they do not touch the same code; queue overlapping ones. Name shared files to the other slice when two start together.

## Review and merge
- Dev thread self-reviews its diff for bugs, runs the local gates, opens each PR with `scripts/pr.sh open` and messages the reviewer thread right away with the line the script prints (PR number and merge order). That message counts as "start". It messages again when the PR turns green and after each requested fix.
- The reviewer may merge any PR that passes review with green CI, in stack order, without asking. It never fixes code itself: failures go back to the owning dev thread. It escalates only blockers, security or secrets concerns, or genuine uncertainty. A "pause" from Matt overrides everything.
- Merge commits only; branches delete themselves on merge. Required CI checks must pass; scripts, not hand-written API calls, do PR chores (`scripts/pr.sh open|status|merge|merged-since`) and refuse unsafe steps.
- After a slice merges, `scripts/deliver.sh` builds the fixtures from main and delivers the zip, pictures and record to the project files (skill `deliver-slice`); the thread then updates the tracker and feature doc and reports.

## Tracking
- A tracker (sheet or file) with queue order and a `NEXT` marker; tickets attach to slices. Work is named Milestone > Feature > Slice > PR; names like "Kerbs: outside edge" never bare letters.
- Check a ticket's status before working it; never work one marked Duplicate, Superseded or Dropped.
- Reversible choices go in `docs/decisions/<slice-slug>.md`, one file per slice (date, choice, alternatives, why). Each slice has its own note file; shared status files change rarely.

## Scheduling and autonomy
- The coordinator chains slices from the backlog in milestone order without asking, within the concurrency limit, and sends a morning digest at 8 AM Pacific: merged work, decisions to review, items queued for Matt's AC test window, blockers.
- Self-heal: on CI failure or stall, retry or fix; if the same thing fails 3 times, pause the slice and report.
- Stop and ask only for goal-changing or irreversible decisions, Matt's machines or accounts, and security or secrets.

## Cycling (keeps token cost down)
- State lives in files, not chat. Reviewer is done after merging 15 PRs; other standing threads cycle when idle and at about 15 items or 24 hours. To cycle: update the handoff note, post "ready to cycle", resolve; a fresh thread of the same role reads the note and continues.
- Cross-thread messages are short and id-only. Resolve finished threads promptly.

## Model casting
Smallest model that fits; Sonnet 5.5 by default. Opus 5.5 only for pre-merge reviews and genuinely hard core pieces (binary format writers such as `.kn5`, hard mesh or terrain math). Never Fable.

## Testing on real hardware
AC and Formula Libre tests happen on Matt's PC, supervised and agreed in advance. Queue items for that window in the log; do not touch his machines otherwise.

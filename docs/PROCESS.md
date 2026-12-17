# How the project runs (threads, review, tracking)

Adapted from the Sim Track Builder project's standing rules; the dev bible's "Operating structure" section has the reasoning. Replace role names and ids when the new project's threads exist.

## Threads
- **One dev thread per feature slice**, ending in a small PR stack. Every slice starts with a one-line "done when", stated in the thread and at the top of the first PR. When the stack merges: update the log, wrap up, resolve. The next slice starts in a fresh thread. Never reuse a dev thread for a second slice; a long one writes a checkpoint in its slice note and asks for a continuation.
- **Standing threads persist as roles, not sessions:** code reviewer, requirements/tracker, standards (dev bible and log), machine setup. Each keeps a short handoff note in `log/threads/<role>.md`: purpose, standing rules, open items, queue, last processed PR or ticket.
- **Concurrency:** at most 4 dev slices at once (3 until the registry refactors have landed), only when they do not touch the same code. When it starts a batch, the coordinator names the shared files each slice may touch in its first message; slices needing the same file are queued, not run together.
- **Short threads:** one slice, at most three PRs per thread. At about 150k tokens of context, write a checkpoint in the slice note and continue in a fresh thread. Start from `scripts/context.sh <topic>`, not by reading every doc. Never wait by polling: end the turn and be woken by the PR event.

## Review and merge
- Dev threads never merge their own PRs. A dev thread self-reviews its diff for bugs, runs the local gates, opens each PR with `scripts/pr.sh open` and messages the reviewer thread right away with the line the script prints (PR number and merge order). That message counts as "start". It messages again when the PR turns green and after each requested fix.
- The reviewer may merge any PR that passes review with green CI, in stack order, without asking. It never fixes code itself: failures go back to the owning dev thread. It escalates only blockers, security or secrets concerns, or genuine uncertainty. A "pause" from Matt overrides everything.
- Merge commits only; branches delete themselves on merge. Required CI checks must pass; scripts, not hand-written API calls, do PR chores (`scripts/pr.sh open|status|merge|merged-since`) and refuse unsafe steps.
- Once its PRs are merged a dev thread resolves; it comes back only if the reviewer finds a bug. It does no delivery, tracker or feature doc work.
- **Once per batch**, a fresh wrap-up thread (Sonnet) runs `scripts/deliver.sh` for the fixtures from main (zip and record, no pictures unless Matt asks: `--renders`), saves them to the project files, and updates the tracker and feature doc for every slice in the batch (skill `deliver-slice`). It is the only tracker writer and assigns ticket ids.

## Architecture and scope (Matt, 17 Dec 2026)
- The Blender scene is the ground truth after import; the kn5 and the `.blend` are both exported from it. The migration runs as nine slices (tracker T-114 to T-122); each ships a working package for the fixtures, so the old path retires stage by stage. Slices 1 to 4 run in order; slices 5 to 7 may then run in parallel within the limit of four.
- V1 is offline and packet-only; A to B, closed circuits and bridges; Desert, Temperate, Forest and Mountain regions.
- Universality is a hard rule: reviewers reject fixture-specific logic.
- The new dev-bible rules (node-group contracts, engine-hosted tests, binary area) apply from the first migration slice.

## Tracking
- A tracker (sheet or file) with queue order and a `NEXT` marker; tickets attach to slices. Work is named Milestone > Feature > Slice > PR; names like "Kerbs: outside edge" never bare letters.
- Check a ticket's status before working it; never work one marked Duplicate, Superseded or Dropped.
- Reversible choices go in `docs/decisions/<slice-slug>.md`, one file per slice (date, choice, alternatives, why). Each slice has its own note file; shared status files change rarely.

## Scheduling and autonomy
- The coordinator chains slices from the backlog in milestone order without asking, within the concurrency limit, and sends a morning digest at 8 AM Pacific: merged work, decisions to review, items queued for Matt's AC test window, blockers.
- Self-heal: on CI failure or stall, retry or fix; if the same thing fails 3 times, pause the slice and report.
- Stop and ask only for goal-changing or irreversible decisions, Matt's machines or accounts, and security or secrets.

## Cycling (keeps token cost down)
- State lives in files, not chat. The reviewer cycles at about 150k tokens of context (roughly 8 merges), not at a merge count; it reviews each stack in a subagent so diffs stay out of its history, and is woken by PR events and dev-thread messages, not by timed self-polling (any timed safety net is a small Haiku or Sonnet thread running `scripts/pr.sh status`). Other standing threads cycle when idle and at about 15 items or 24 hours. To cycle: update the handoff note, post "ready to cycle", resolve; a fresh thread of the same role reads the note and continues.
- Cross-thread messages are short and id-only. Resolve finished threads promptly.

## Model casting
Smallest model that fits; Sonnet 5.5 by default for slices, docs, deliveries, tracker and reviewer chores. The coordinator names the model when it starts a thread. Opus 5.5 only for pre-merge reviews and genuinely hard core pieces (binary format writers such as `.kn5`, hard mesh or terrain math). Never Fable.

## Testing on real hardware
AC and Formula Libre tests happen on Matt's PC, supervised and agreed in advance. Queue items for that window in the log; do not touch his machines otherwise.

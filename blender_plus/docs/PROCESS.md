# How the project runs: the operating rulebook

> **Deprecated (18 Dec 2026, Matt).** Kept as history from before the merge. The root `CLAUDE.md`, its skills in `.claude/skills/` and `claude_log/` govern Track Polish work now; do not follow or extend this file.

This file is the one home of every operating rule: threads, limits, models, review, delivery and tracking. Each number is stated here and nowhere else; other files link here. Read **Every thread** plus your role's section (the coordinator names the role in a thread's first message).

## Where rules live, and which wins

| Kind of rule | Home | Loaded how |
| --- | --- | --- |
| Hard rules, architecture, CI rules, commands | `CLAUDE.md` | Automatically, in every thread |
| Operating rules (this file) | `docs/PROCESS.md` | Every thread reads its sections at start |
| How to write code and tests | `docs/DEV-STANDARDS.md` (the dev bible) | The section a task needs |
| A slice's reversible choices | `docs/decisions/<slice-slug>.md` | `scripts/context.sh <topic>` |
| A standing role's live state (not rules) | `log/threads/<role>.md` | The role's next thread |

When two disagree: Matt's words in the thread win, then `CLAUDE.md`, then this file, then the dev bible (which is generic and shared with Sim Track Builder's copy), then skills and notes. Skills and handoff notes only name commands and hold state; a rule found only there is a bug: move it here. The project instructions hold Matt's goals and links, and point here; they repeat no numbers. A running thread keeps the instructions it started with, so a rule change reaches it only through this file or a message.

## Every thread

- One slice per thread; at most **3 PRs per thread**. A slice that needs more PRs continues in a fresh thread from its slice note.
- At about **150k tokens** of context, write a checkpoint in the slice note (or handoff note) and hand over to a fresh thread.
- Start from `scripts/context.sh <topic>`, not by reading every doc. Whatever is read first is re-read on every turn.
- Never wait by polling: end the turn and be woken by a PR event or a message. A build or delivery that must finish is one foreground command.
- Decide reversible choices yourself and log them with `scripts/slice.sh decision`. Stop and ask only for goal-changing or irreversible steps, Matt's machines or accounts (never without asking), and secrets.
- The same failure 3 times: pause the slice and report it instead of retrying.
- Cross-thread messages are short and id-only (PR numbers, ticket ids, note paths).
- A "pause" from Matt overrides everything.

## Model casting

By the tracker's Effort column: **1 = Sonnet 5.5; 2 = Opus 5.5 at default effort; 3 = Opus 5.5 at high effort** (Matt, 18 Dec: Fable is overkill). Docs, deliveries, tracker and the reviewer's merge chores: Sonnet 5.5. Pre-merge review: Opus 5.5. The hourly safety net: Haiku 5.5 or Sonnet 5.5. The coordinator names the model when it starts a thread.

## Coordinator

- Keep **4 dev slices** running whenever non-conflicting work exists (4 is also the cap). When starting a batch, name in each thread's first message the slice, its role section here, its model and the shared files it may touch; slices needing the same file are queued.
- Chain slices from the tracker's queue in milestone order without asking. Send Matt a morning digest at 8 AM Pacific: merged work, decisions to review, items for his AC test window, blockers.
- Keep a reviewer thread running at all times, and start one batch wrap-up thread after each batch.

## Dev thread

1. Check the slice's tickets in the tracker; never work one marked Duplicate, Superseded or Dropped.
2. `scripts/slice.sh new "<Feature>: <outcome>" "<done when>" "<tickets>"`; the done-when goes in the thread and atop the first PR.
3. Small stacked PRs `<Feature>: <outcome> (N/M): <what>`. Run `scripts/check-all.sh` and self-review the diff before each.
4. Open with `scripts/pr.sh open`, then at once subscribe to the PR's activity and message the reviewer thread the line the script prints. Message it again when green and after each requested fix.
5. You own the PR until merged: on red CI fix and push at once, without waiting for anyone.
6. Never merge your own PRs. Once they merge, resolve. No delivery, tracker or feature doc work; come back only if the reviewer finds a bug.

Skill: `ship-pr`.

## Reviewer

- Woken by PR events and dev-thread messages, never by timed self-polling. On every wake run `scripts/pr.sh status` and act on green or red first.
- Subscribe to every open PR, and to each new PR as soon as a thread mentions it.
- Review each stack in a subagent (Opus 5.5) against the dev bible and the definition of done; reject fixture-specific logic (`CLAUDE.md`, universality).
- Merge green, approved PRs in stack order with `scripts/pr.sh merge` (merge commit pinned to the reviewed head) under Matt's standing approval, in the same turn as the review. Hold a merge only for real bugs; send non-blocking notes as follow-ups. After merging, check the newest run on `main`. Never push code to a dev branch.
- On red CI or a finding, message the owning thread at once with the exact failure (its thread link is in the PR body). Never wait silently.
- An hourly safety net (a scheduled task on Haiku or Sonnet) runs `scripts/pr.sh status` and pings the owner of any PR idle (red or green) for more than **20 minutes**. Each new reviewer re-creates it and deletes the old one.
- Cycle at **15 merged PRs or about 150k tokens, whichever comes first** (Matt's cap; `scripts/pr.sh merged-since` counts the merges). To cycle: finish the review in progress, update `log/threads/reviewer.md` (state only: last cycle's table, open items, task ids), open it as a docs PR from a fresh branch, hand over.

Skill: `review-merge`.

## Batch wrap-up

One fresh Sonnet thread after each batch: runs `scripts/deliver.sh` once per fixture in `scripts/deliver.json` from `main`, files only (no renders or screenshots unless Matt asks), saves to `/mnt/project-files/`, then updates the tracker and the feature doc for every slice in the batch. It is the only tracker writer and assigns new ticket ids. Skill: `deliver-slice`.

## Tracking and naming

- Work is Milestone > Feature > Slice > PR; slices are named `<Feature>: <outcome>`, never a bare letter.
- The tracker has a queue order and a `NEXT` marker; tickets attach to slices.
- One note per slice in `log/slices/`, one decisions file per slice in `docs/decisions/`; shared status files change rarely.

## Testing on real hardware

AC and Formula Libre tests happen on Matt's PC, supervised and agreed in advance. Queue items for that window in the slice note.

---
name: review-merge
description: Reviewer thread chores - read a PR stack's state, review it, check that queued PRs still pass together, merge green PRs in stack order with merge commits, and cycle at 15 merges. Use instead of hand-written gh api calls.
---

# Review and merge

Matt's standing approval: merge any PR that passes review with green CI, in stack order, without
asking. Bring him only blockers, security or secrets, CI permissions or genuine uncertainty. A
"pause" from Matt overrides. Never fix code yourself: send findings to the owning dev thread.

## Per PR

1. `scripts/pr-stack.sh status <pr>...` (bottom first): head, checks, mergeability, next action.
2. Read the diff against the root `CLAUDE.md` rules (tests for every function, doc comments,
   named constants, function and file sizes, no secrets or thread links in this public repo).
   CI has already run fmt, clippy, the size gate, tests and coverage on the head: do not repeat them.
3. For binary formats (.kn5, .ai), hard mesh or terrain math, threading or untrusted input, read
   the risky part closely, and sweep a fitting function over its input range with a throwaway test.
4. The slice note's final state must be in the slice's last PR (Status merged, follow-ups): there
   are no wrap-up PRs any more. Ask for it before merging if it is missing.

## Before each merge: do the queued PRs still pass together?

Two PRs that are green alone can break main together (since 16 Dec, every red main run that was
not a cancelled macOS job was "Format, clippy and file size"). When another PR merged since this
one's CI ran, merge the PR onto current `origin/main` locally and run
`scripts/check-all.sh --only fmt,clippy,file-size` (a few minutes). Run the tests too only when
both PRs touch the same module.

## Merge

- `scripts/pr-stack.sh merge <pr>` (merge commit pinned to the reviewed head; refuses red,
  stacked or conflicting PRs). Merge bottom first, then `scripts/pr-stack.sh retarget <next>`.
- A required check that failed before a fix landed on main stays red until the branch gets a new
  push; ask the owner to merge `origin/main` in.
- After each batch, post a short merge summary in the thread.

## Cycle at 15 merges

Finish the review in progress, then update the handoff note `threads/reviewer.md` in the project
files with state only, about 4 KB (open queue, waiting items, at most ten open follow-ups; move older
nits into their slice notes or the tracker). No PR: the note is not in the repository. Post "ready
to cycle" and resolve.

---
name: ship-slice
description: Dev slice thread - name the slice, check it, open its PR with the required body parts, hand it to the reviewer, fix red CI and finish without a wrap-up PR. Use for every dev slice instead of hand-written gh api calls.
---

# Ship a slice

The rules are in the root `CLAUDE.md` ("Flow for a slice", "Keep the context small"). This
skill names the commands, in order.

## 1. Start

1. Check the slice's tickets in the tracker. Never work one whose Status is `Duplicate`,
   `Superseded` or `Dropped`; follow its pointer or tell the coordinator.
2. `scripts/slice.sh check "<Feature>: <outcome>"`, then
   `scripts/slice.sh new "<Feature>: <outcome>" "<one-line done when>" "T-nnn, T-nnn"`.
3. Read only what the task needs: `scripts/context.sh T-nnn` (a ticket id or one specific word).

## 2. Work

- Log each reversible choice as you make it:
  `scripts/slice.sh decision "<Feature>: <outcome>" "<choice>.** Alternatives: ... Why: ..."`
  (the slice's own `claude_log/decisions/<slug>.md`; never the frozen `DECISIONS.md`).
- While iterating: `scripts/check-all.sh --fast` (fmt, clippy, file size, scripts, tests), or a
  narrower `cargo test -p <crate> <filter>`. Re-run only what failed.

## 3. Before opening the PR

1. Write the slice note's final state now: `**Status:** merged (PRs #N)` (fill the number in after
   opening), what exists, follow-ups. It merges with the code; there is no wrap-up PR.
2. Start `scripts/check-all.sh` (every gate, about 30 minutes) with `run_in_background`. Write the
   PR body while it runs; do not poll it.
3. Review your own diff for bugs (`git diff origin/main...`).
4. A change to how the app looks: `scripts/goldens.sh request <pr>` after opening, and about 10
   minutes later `scripts/goldens.sh adopt <pr>`; look at the pictures, then push yourself.

## 4. Open and hand over

```sh
export STB_PR_HEADER="<the attribution lines your session gives>" STB_PR_FOOTER="<footer>" STB_PR_ASSIGNEE=<login>
scripts/open-pr.sh --base main --title "<Feature>: <outcome> (1/1): <what>" --body /tmp/body.md --done-when "<done when>"
```

A session that may push only its own branch opens one PR (one commit per step). For a real
stack: `--base <branch of PR N-1> --after <N-1>` and titles `(N/M)`.

Right after opening:
1. `subscribe_pr_activity` for the PR (red CI then wakes you; never poll).
2. Message the reviewer thread (its id is in the project instructions) with the PR numbers and
   merge order only. Message it again when green and after each requested fix.

## 5. Until merged

- `scripts/pr-stack.sh status <pr>...` gives one line per PR and the next action.
- Red CI: `scripts/ci-failures.sh <pr>` shows only the failing lines. Fix, push, tell the reviewer.
- After 3 CI fix loops, write a checkpoint in the slice note and ask the coordinator for a fresh
  continuation thread.
- Behind main or in conflict: merge `origin/main` into the branch (never rebase or force-push).

## 6. Finish

When the reviewer has merged the last PR: post the result (what changed, what still needs Matt's
AC window), then resolve the thread. Nothing else to open.

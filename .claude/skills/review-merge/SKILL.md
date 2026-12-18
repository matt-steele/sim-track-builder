---
name: review-merge
description: Reviewer thread chores - read a PR stack's state, merge green PRs in stack order with merge commits, and count merges toward the reviewer's cycle. Use instead of hand-written gh api calls.
---

# Review and merge

The reviewer's rules (wakes, subscriptions, messages, the safety net, when to cycle) are in
`docs/PROCESS.md`, "Reviewer". The review itself (reading the diff against
`docs/DEV-STANDARDS.md`) is yours; these commands do the mechanical parts and refuse unsafe ones.

```sh
scripts/pr.sh status <pr>...       # bottom of the stack first; one line each
scripts/pr.sh merge <pr>           # merge commit pinned to the reviewed head
scripts/pr.sh merged-since <pr>    # <pr> = your cycle's handoff PR (log/threads/reviewer.md)
```

- `merge` refuses unless the PR is open on `main`, every check on its head passed (or
  was skipped), and GitHub reports it conflict-free. A refusal prints the status line
  with the reason; send that back to the dev thread by PR number.
- Merge bottom first. After a merge GitHub retargets the next PR to `main` when the
  merged branch deletes itself; run `status` again before merging it.
- `merged-since` prints the merges since your handoff PR and how many remain before
  the merge cap. Cycle at the cap or at about 150k tokens, whichever comes first, as
  `docs/PROCESS.md` says.

---
name: ship-pr
description: Start a slice, log its decisions, open its stacked PRs with the required body parts, watch them go green and hand them to the reviewer. Use for every dev slice instead of hand-written gh api calls.
---

# Ship a slice's PRs

The dev thread's rules (PRs per thread, hand-over, who merges) are in `docs/PROCESS.md`,
"Dev thread". This skill names the commands.

## Start

```sh
scripts/slice.sh new "<Feature>: <outcome>" "<one-line done when>" "T-93, T-94"
```

Creates `log/slices/<slug>.md` (refuses a bad name or an existing note). Check the
tickets' Status in the tracker first; never work a Duplicate, Superseded or Dropped one.

## While working

Log each reversible choice as you make it, bold choice first:

```sh
scripts/slice.sh decision "<Feature>: <outcome>" "<the choice>.** Alternatives: ... Why: ..."
```

It goes in the slice's own file, `docs/decisions/<slice-slug>.md`, dated today.

## Open the PRs

1. `scripts/check-all.sh` (all gates green), then review your own diff for bugs.
2. Write the body to a file outside the repo: the attribution lines your session gives
   first, then what changed and why, the requirement and ticket ids, how to try it.
3. Open each PR, bottom of the stack first:

```sh
scripts/pr.sh open --title "<Feature>: <outcome> (1/2): <what>" --body /tmp/body.md \
  --done-when "<done when>" --assignee <owner login>
scripts/pr.sh open --title "<Feature>: <outcome> (2/2): <what>" --body /tmp/body2.md \
  --base <branch of PR 1> --after <PR 1 number> --assignee <owner login>
```

The script checks the title, puts the done-when line under the attribution lines, adds
"Merge after #N", then assigns and requests review (best effort, notes what it skipped).
Its last line is the message for the reviewer.

**Right after each open, message the reviewer thread** (Matt's rule) with that line:
the PR number and merge order only. Use the reviewer thread your instructions name, or find it with `list_threads`
(its title mentions review; after a cycle, the newest). Don't wait for green.

**Also subscribe to the PR's activity right after each open** (`subscribe_pr_activity`; a shell script
cannot do it, so `pr.sh open` ends with a reminder line). Red CI then wakes you: fix and push at
once, without waiting for the reviewer, and message the reviewer when green. If the tool says another
session already watches the PR, tell the reviewer you cannot see its CI and check `pr.sh status` yourself.

## Until merged

```sh
scripts/pr.sh status <pr>...
```

One line per PR ending in the next action: `fix the red checks (names)`, `wait for
checks`, `merge main into the branch (conflict)`, or `green: notify the reviewer`. When
green (and after every fix the reviewer asked for), message the reviewer thread again
with the PR number and "green". Subscribe
to the PR's activity rather than polling. When a PR changes how the pictures look, tick
`- [x] Changes the picture` in its body: the visual check then compares with the base
build, reports the differences and passes (no goldens to remake).

After the stack merges, resolve the thread. Delivery, tracker and feature doc belong to
the batch wrap-up thread, not to you.

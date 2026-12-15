#!/usr/bin/env bash
# Helpers for reading and driving GitHub pull requests from scripts, so threads stop
# issuing (and mistyping) the same REST calls by hand. Everything goes through `gh api`
# (REST only: the cloud sessions refuse GraphQL and `gh pr`). Sourced by
# scripts/pr-stack.sh, scripts/ci-failures.sh, scripts/open-pr.sh and
# scripts/tests/test-gh-pr.sh.

# The program that talks to GitHub. Tests point this at a fake that serves fixtures.
STB_GH="${STB_GH:-gh}"
# Checks whose name matches this extended regular expression never block a merge:
# macOS is a test target only and its runners are often cancelled for capacity
# (see `continue-on-error` in .github/workflows/rust.yml).
STB_OPTIONAL_CHECKS="${STB_OPTIONAL_CHECKS:-macos}"
# How many check runs to ask for in one page (GitHub's maximum).
STB_CHECKS_PAGE_SIZE=100
# How many log lines log_excerpt prints when not told.
STB_LOG_LINES="${STB_LOG_LINES:-40}"
# The merge method the project uses: merge commits, never squash or rebase.
STB_MERGE_METHOD=merge

# Prints "owner/name" for this repository: $STB_REPO if set, else from the origin remote.
stb_repo() {
  if [ -n "${STB_REPO:-}" ]; then
    echo "$STB_REPO"
    return 0
  fi
  local url
  url=$(git remote get-url origin 2>/dev/null) || {
    echo "stb_repo: no origin remote; set STB_REPO=owner/name" >&2
    return 1
  }
  # Accept https://host/owner/name(.git) and git@host:owner/name(.git).
  url=${url%.git}
  url=${url%/}
  echo "$url" | sed -E 's#^.*[:/]([^/:]+/[^/]+)$#\1#'
}

# Calls the GitHub REST API: gh_api <path under repos/owner/name, or ""> [gh api options...].
gh_api() {
  local path=$1
  shift
  "$STB_GH" api "repos/$(stb_repo)${path:+/$path}" "$@"
}

# Prints the repository's default branch (the branch a stack finally merges into).
default_branch() {
  gh_api "" --jq .default_branch
}

# Prints one pull request as "state merged base head sha mergeable" (space separated;
# state is open or closed, merged and mergeable are true, false or null).
pr_fields() {
  gh_api "pulls/$1" --jq '[.state, .merged, .base.ref, .head.ref, .head.sha, .mergeable] | map(tostring) | join(" ")'
}

# Prints the latest check runs of commit $1, one per line, as "conclusion<TAB>id<TAB>name"
# (conclusion is "pending" while a check is queued or running).
check_lines() {
  gh_api "commits/$1/check-runs?per_page=$STB_CHECKS_PAGE_SIZE" \
    --jq '.check_runs[] | [(.conclusion // "pending"), (.id | tostring), .name] | join("\t")'
}

# Reads check_lines output on stdin and prints "pass fail pending" counts. Optional
# checks (STB_OPTIONAL_CHECKS) are left out; skipped and neutral checks count as passes.
count_checks() {
  awk -F '\t' -v optional="$STB_OPTIONAL_CHECKS" '
    $3 ~ optional { next }
    $1 == "pending" { pending++; next }
    $1 == "success" || $1 == "skipped" || $1 == "neutral" { pass++; next }
    { fail++ }
    END { printf "%d %d %d\n", pass, fail, pending }'
}

# Says what a pull request needs next, from its facts:
#   pr_verdict <state> <merged> <base> <default branch> <failed checks> <pending checks> [mergeable]
# Prints one of: merged, closed, conflict, failing, waiting, stacked, ready.
# "conflict" means GitHub cannot merge the branch into its base as it stands.
# "stacked" means green but based on another PR's branch, so it must be retargeted
# (after the PR below it merges) before it can merge; "ready" means green on the default branch.
pr_verdict() {
  local state=$1 merged=$2 base=$3 default=$4 fail=$5 pending=$6 mergeable=${7:-true}
  if [ "$merged" = true ]; then
    echo merged
  elif [ "$state" != open ]; then
    echo closed
  elif [ "$mergeable" = false ]; then
    echo conflict
  elif [ "$fail" -gt 0 ]; then
    echo failing
  elif [ "$pending" -gt 0 ]; then
    echo waiting
  elif [ "$base" != "$default" ]; then
    echo stacked
  else
    echo ready
  fi
}

# Prints one status line for pull request $1, given the default branch $2:
#   "#12 ready base=main head=feature checks=10/0/0 (pass/fail/pending)"
pr_status_line() {
  local number=$1 default=$2 state merged base head sha mergeable pass fail pending
  read -r state merged base head sha mergeable < <(pr_fields "$number") || return 1
  [ -n "${sha:-}" ] || return 1
  if [ "$merged" = true ] || [ "$state" != open ]; then
    # A merged or closed PR's checks no longer matter, so do not fetch them.
    pass=- fail=0 pending=0
  else
    read -r pass fail pending < <(check_lines "$sha" | count_checks)
  fi
  echo "#$number $(pr_verdict "$state" "$merged" "$base" "$default" "$fail" "$pending" "$mergeable") base=$base head=$head checks=$pass/$fail/$pending (pass/fail/pending)"
}

# Cuts a job log down to what failed: the $2 lines (default 40) up to and including the
# first "##[error]" line of log file $1, with the timestamps removed. A log with no
# error marker prints its last $2 lines instead.
log_excerpt() {
  local file=$1 lines=${2:-$STB_LOG_LINES} at
  at=$(grep -n -m1 '##\[error\]' "$file" | cut -d: -f1)
  if [ -n "$at" ]; then
    head -n "$at" "$file" | tail -n "$lines"
  else
    tail -n "$lines" "$file"
  fi | sed -E 's/^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9:.]+Z //'
}
# Builds a pull request body on stdout from its parts, in the project's fixed order:
#   compose_pr_body <header> <done when> <merge after PR number or ""> <body file> <footer>
# The header holds the attribution lines the project instructions require first; the
# footer holds the session's generated-by lines. Empty parts are left out.
compose_pr_body() {
  local header=$1 done_when=$2 after=$3 body_file=$4 footer=$5
  [ -z "$header" ] || printf '%s\n\n' "$header"
  [ -z "$done_when" ] || printf '**Done when:** %s\n\n' "$done_when"
  [ -z "$after" ] || printf 'Merge after #%s.\n\n' "$after"
  cat "$body_file"
  [ -z "$footer" ] || printf '\n%s\n' "$footer"
}

# Prints a status line for each pull request of a stack, bottom first, then one "Next:"
# line saying the single action the stack needs now: stack_status <pr>...
stack_status() {
  local default number line verdict next=""
  default=$(default_branch) || return 1
  for number in "$@"; do
    line=$(pr_status_line "$number" "$default") || {
      echo "stack_status: cannot read #$number" >&2
      return 1
    }
    echo "$line"
    # The first PR that is not merged decides what happens next.
    verdict=$(echo "$line" | cut -d' ' -f2)
    if [ -z "$next" ] && [ "$verdict" != merged ]; then
      next=$(next_action "$number" "$verdict")
    fi
  done
  echo "Next: ${next:-nothing, every PR is merged}"
}

# Prints the action for the lowest unmerged pull request $1 with verdict $2.
next_action() {
  case "$2" in
    ready) echo "merge #$1 (scripts/pr-stack.sh merge $1)" ;;
    stacked) echo "retarget #$1 to the default branch (scripts/pr-stack.sh retarget ...)" ;;
    waiting) echo "wait for #$1's checks" ;;
    conflict) echo "merge #$1's base branch into it and resolve the conflict" ;;
    failing) echo "fix #$1's failing checks (scripts/ci-failures.sh $1)" ;;
    *) echo "#$1 is closed without merging; ask before going on" ;;
  esac
}

# Points the lowest open pull request of a stack at the default branch once every PR
# below it has merged: stack_retarget <pr>... (bottom first). Does nothing when it
# already targets the default branch. With STB_DRY_RUN=1 it only says what it would do.
stack_retarget() {
  local default number state merged base rest
  default=$(default_branch) || return 1
  for number in "$@"; do
    read -r state merged base rest < <(pr_fields "$number") || return 1
    # Merged PRs are done; the first one that is not is the one to look at.
    [ "$merged" = true ] && continue
    if [ "$state" != open ]; then
      echo "stack_retarget: #$number is closed without merging; stopping" >&2
      return 1
    fi
    if [ "$base" = "$default" ]; then
      echo "#$number already targets $default"
    elif [ "${STB_DRY_RUN:-}" = 1 ]; then
      echo "#$number would be retargeted from $base to $default"
    else
      gh_api "pulls/$number" -X PATCH -f base="$default" --jq .base.ref >/dev/null || return 1
      echo "#$number retargeted from $base to $default"
    fi
    return 0
  done
  echo "every PR is merged; nothing to retarget"
}

# Merges pull request $1 with a merge commit, but only when it is "ready": open, on the
# default branch and green on every required check. Refuses otherwise and says why.
stack_merge() {
  local number=$1 default line verdict
  default=$(default_branch) || return 1
  line=$(pr_status_line "$number" "$default") || return 1
  verdict=$(echo "$line" | cut -d' ' -f2)
  if [ "$verdict" != ready ]; then
    echo "stack_merge: not merging, $line" >&2
    return 1
  fi
  gh_api "pulls/$number/merge" -X PUT -f merge_method="$STB_MERGE_METHOD" --jq .message
}

# Carries a fix up a local stack of branches: merges each branch into the one above it
# and pushes, so upper PRs keep containing the lower ones: stack_sync <branch>... (bottom first).
# Stops at the first conflict, leaving that merge in progress to resolve by hand.
stack_sync() {
  local lower="" branch start
  start=$(git rev-parse --abbrev-ref HEAD) || return 1
  for branch in "$@"; do
    if [ -n "$lower" ]; then
      git checkout --quiet "$branch" || return 1
      if ! git merge --no-edit --quiet "$lower"; then
        echo "stack_sync: conflict merging $lower into $branch; resolve, commit and rerun" >&2
        return 1
      fi
      git push --quiet origin "$branch" || return 1
      echo "$branch now contains $lower"
    fi
    lower=$branch
  done
  git checkout --quiet "$start"
}

# Prints, for each failed required check of commit $1, its name and the part of its log
# that shows the failure (log_excerpt), so nobody has to page through a whole log.
failed_check_logs() {
  local sha=$1 conclusion id name log found=0
  log=$(mktemp "${TMPDIR:-/tmp}/stb-ci-log.XXXXXX")
  while IFS=$'\t' read -r conclusion id name; do
    # Passing, pending and optional checks are not failures to explain.
    case "$conclusion" in success | skipped | neutral | pending) continue ;; esac
    echo "$name" | grep -Eq -- "$STB_OPTIONAL_CHECKS" && continue
    found=1
    echo "== $name ($conclusion) =="
    if gh_api "actions/jobs/$id/logs" >"$log" 2>/dev/null; then
      log_excerpt "$log"
    else
      echo "(no log available for job $id)"
    fi
  done < <(check_lines "$sha")
  rm -f "$log"
  [ "$found" -eq 1 ] || echo "no failed required checks"
}

# Opens a pull request from branch $2 into $1 with title $3 and the body in file $4,
# then assigns it to and requests a review from $5 (both best effort). Prints "#N url".
open_pr() {
  local base=$1 head=$2 title=$3 body_file=$4 assignee=${5:-} created number
  created=$(gh_api pulls -X POST -f base="$base" -f head="$head" -f title="$title" \
    -F body=@"$body_file" --jq '"\(.number) \(.html_url)"') || return 1
  number=${created%% *}
  if [ -n "$assignee" ]; then
    # Separate calls, so a refused review request cannot hide the new PR's number.
    gh_api "issues/$number/assignees" -X POST -f "assignees[]=$assignee" --jq .number >/dev/null 2>&1 || true
    gh_api "pulls/$number/requested_reviewers" -X POST -f "reviewers[]=$assignee" --jq .number >/dev/null 2>&1 || true
  fi
  echo "#$created"
}

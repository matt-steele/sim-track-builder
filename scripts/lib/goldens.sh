#!/usr/bin/env bash
# Helpers for taking visual goldens from CI, which is their only source. The "Refresh
# visual goldens" workflow renders them from a pull request's head commit and pushes the
# result to a side branch; the thread then takes that commit onto its own branch and
# pushes it itself. The push has to come from the thread: GitHub does not run a pull
# request's required checks for a commit pushed by a workflow's own token, so a commit
# the workflow pushed to the PR branch would leave the PR blocked.
# Needs scripts/lib/gh-pr.sh (gh_api, default_branch) to be sourced first.
# Sourced by scripts/goldens.sh and scripts/tests/test-goldens.sh.

# The workflow that renders the goldens.
STB_GOLDENS_WORKFLOW=refresh-visual-goldens.yml
# The side branch for pull request N is this prefix followed by N. The workflow file
# spells the same prefix (it cannot source this file); a test keeps the two in step.
STB_GOLDENS_BRANCH_PREFIX=ci-goldens/pr-
# The git remote the side branch is fetched from. Tests point this at a local repository.
STB_GOLDENS_REMOTE="${STB_GOLDENS_REMOTE:-origin}"

# Prints the side branch that holds CI's goldens for pull request $1 (a number).
goldens_branch() {
  local pr=$1
  case "$pr" in
    '' | *[!0-9]*)
      echo "goldens_branch: '$pr' is not a pull request number" >&2
      return 1
      ;;
  esac
  echo "$STB_GOLDENS_BRANCH_PREFIX$pr"
}

# Asks CI to render the goldens for pull request $1 from its current head commit.
goldens_request() {
  local pr=$1 branch
  branch=$(goldens_branch "$pr") || return 1
  # The workflow definition on the default branch is the one that runs.
  gh_api "actions/workflows/$STB_GOLDENS_WORKFLOW/dispatches" -X POST \
    -f "ref=$(default_branch)" -f "inputs[pr]=$pr" >/dev/null || return 1
  echo "Requested goldens for #$pr. When the run has finished (about 10 minutes), run: scripts/goldens.sh adopt $pr"
  echo "It lands on $branch; do not push to the PR's branch until you have adopted it."
}

# Takes CI's goldens for pull request $1 onto the current branch: fast-forwards to the
# side branch's commit when it was rendered from the commit checked out here.
# Fails (changing nothing) while the goldens are missing or belong to another commit.
goldens_adopt() {
  local pr=$1 branch head parent
  branch=$(goldens_branch "$pr") || return 1
  # Step 1: get the side branch; it does not exist until a run has finished.
  if ! git fetch --quiet "$STB_GOLDENS_REMOTE" "$branch" 2>/dev/null; then
    echo "No goldens for #$pr yet: the run has not finished, or none was requested (scripts/goldens.sh request $pr)." >&2
    return 1
  fi
  # Step 2: the goldens are only valid for the code they were rendered from.
  head=$(git rev-parse HEAD)
  parent=$(git rev-parse "FETCH_HEAD^")
  if [ "$parent" != "$head" ]; then
    echo "The goldens on $branch were rendered from ${parent:0:7}, but ${head:0:7} is checked out." >&2
    echo "Wait for the run to finish, or request again after pushing: scripts/goldens.sh request $pr" >&2
    return 1
  fi
  # Step 3: nothing to take when CI drew the same pictures.
  if git diff --quiet HEAD FETCH_HEAD; then
    echo "The goldens already match CI's renders; nothing to adopt."
    return 0
  fi
  # Step 4: take CI's commit as it is, so the goldens are exactly what CI drew.
  git merge --quiet --ff-only FETCH_HEAD || return 1
  git diff --stat "$head" HEAD
  echo "Adopted CI's goldens. Look at the pictures, then push this branch: your push starts the PR's checks."
}

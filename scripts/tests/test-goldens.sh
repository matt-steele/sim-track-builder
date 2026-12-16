#!/usr/bin/env bash
# Unit tests for scripts/lib/goldens.sh: one test per function (NFR-10). Runs offline:
# GitHub is replaced by scripts/tests/fixtures/fake-gh.sh and the remote by a throwaway
# local repository that plays the part of the refresh workflow.
# Usage: scripts/tests/test-goldens.sh   (exits non-zero if any test fails)
set -uo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
work="$(mktemp -d "${TMPDIR:-/tmp}/stb-goldens-test.XXXXXX")"
trap 'rm -rf "$work"' EXIT

export STB_GH="$here/fixtures/fake-gh.sh"
export STB_REPO=owner/repo
export FAKE_GH_DIR="$work/gh"
mkdir -p "$FAKE_GH_DIR"
# shellcheck source=scripts/lib/gh-pr.sh
. "$here/../lib/gh-pr.sh"
# shellcheck source=scripts/lib/goldens.sh
. "$here/../lib/goldens.sh"

# The pull request number used throughout, and the golden file the stand-in CI redraws.
pr=7
golden=godot/tests/golden/oval.png

failures=0
# Compares two values and reports a failure with the test's name.
assert_eq() {
  if [ "$2" != "$3" ]; then
    echo "FAIL $1: expected '$2', got '$3'"
    failures=$((failures + 1))
  fi
}
# Reports a failure if the command that just ran succeeded when it should not have.
assert_fails() {
  if [ "$2" -eq 0 ]; then
    echo "FAIL $1: expected a failure"
    failures=$((failures + 1))
  fi
}
# Reports a failure unless text $2 contains $3.
assert_has() {
  case "$2" in
    *"$3"*) ;;
    *)
      echo "FAIL $1: '$3' not in '$2'"
      failures=$((failures + 1))
      ;;
  esac
}
# Runs git in directory $1 as a fixed test author, quietly.
git_in() {
  local dir=$1
  shift
  git -C "$dir" -c user.name=test -c user.email=test@example.invalid "$@" >/dev/null 2>&1
}
# Makes a remote and a clone of it in $work/$1 with one commit holding a golden.
make_repos() {
  local name=$1
  git init --quiet --bare "$work/$name/remote.git"
  git clone --quiet "$work/$name/remote.git" "$work/$name/clone" 2>/dev/null
  mkdir -p "$work/$name/clone/$(dirname "$golden")"
  echo old >"$work/$name/clone/$golden"
  git_in "$work/$name/clone" add --all
  git_in "$work/$name/clone" commit -m "work"
}
# Plays the refresh workflow for the clone in $work/$1: commits golden content $2 on top
# of the clone's HEAD and pushes it to the side branch, leaving the clone where it was.
ci_renders() {
  local clone="$work/$1/clone" content=$2 start
  start=$(git -C "$clone" rev-parse HEAD)
  echo "$content" >"$clone/$golden"
  git_in "$clone" add --all
  git_in "$clone" commit --allow-empty -m "Refresh visual goldens from CI"
  git_in "$clone" push --force origin "HEAD:refs/heads/$(goldens_branch "$pr")"
  git_in "$clone" reset --hard "$start"
}

test_goldens_branch() {
  assert_eq "branch name" "ci-goldens/pr-12" "$(goldens_branch 12)"
  goldens_branch "12; rm" 2>/dev/null
  assert_fails "branch refuses non-number" $?
  goldens_branch "" 2>/dev/null
  assert_fails "branch refuses empty" $?
  # The workflow cannot source the library, so it must spell the same prefix.
  assert_has "workflow uses the prefix" \
    "$(cat "$here/../../.github/workflows/$STB_GOLDENS_WORKFLOW")" "refs/heads/${STB_GOLDENS_BRANCH_PREFIX}\$PR"
}

test_goldens_request() {
  local out
  echo '{"default_branch":"trunk"}' >"$FAKE_GH_DIR/GET_repos_owner_repo"
  : >"$FAKE_GH_DIR/POST_repos_owner_repo_actions_workflows_refresh_visual_goldens_yml_dispatches"
  : >"$FAKE_GH_DIR/calls.log"
  out=$(goldens_request "$pr")
  assert_eq "request succeeds" 0 $?
  assert_has "request says what is next" "$out" "scripts/goldens.sh adopt $pr"
  assert_has "request runs the default branch's workflow" "$(cat "$FAKE_GH_DIR/calls.log")" "field ref=trunk"
  assert_has "request passes the PR" "$(cat "$FAKE_GH_DIR/calls.log")" "field inputs[pr]=$pr"
  goldens_request "abc" 2>/dev/null
  assert_fails "request refuses non-number" $?
  # A refused dispatch is reported as a failure.
  rm "$FAKE_GH_DIR/POST_repos_owner_repo_actions_workflows_refresh_visual_goldens_yml_dispatches"
  goldens_request "$pr" >/dev/null 2>&1
  assert_fails "request reports a refused dispatch" $?
}

test_goldens_adopt() {
  local clone="$work/adopt/clone" out before
  make_repos adopt
  # No side branch yet: nothing changes.
  out=$(cd "$clone" && goldens_adopt "$pr" 2>&1)
  assert_fails "adopt without goldens" $?
  assert_has "adopt without goldens says why" "$out" "No goldens for #$pr yet"
  # Goldens rendered from this commit are taken as CI's own commit.
  ci_renders adopt new
  out=$(cd "$clone" && goldens_adopt "$pr" 2>&1)
  assert_eq "adopt succeeds" 0 $?
  assert_eq "adopt takes the golden" new "$(cat "$clone/$golden")"
  assert_eq "adopt takes CI's commit" "Refresh visual goldens from CI" "$(git -C "$clone" log -1 --format=%s)"
  assert_has "adopt says to push" "$out" "push this branch"
  # Goldens rendered from an older commit are refused.
  echo more >"$clone/notes.txt"
  git_in "$clone" add --all
  git_in "$clone" commit -m "more work"
  before=$(git -C "$clone" rev-parse HEAD)
  out=$(cd "$clone" && goldens_adopt "$pr" 2>&1)
  assert_fails "adopt refuses stale goldens" $?
  assert_eq "stale goldens change nothing" "$before" "$(git -C "$clone" rev-parse HEAD)"
  # A run that drew the same pictures leaves the branch alone.
  ci_renders adopt new
  out=$(cd "$clone" && goldens_adopt "$pr" 2>&1)
  assert_eq "adopt with matching goldens succeeds" 0 $?
  assert_has "matching goldens are reported" "$out" "nothing to adopt"
  assert_eq "matching goldens change nothing" "$before" "$(git -C "$clone" rev-parse HEAD)"
}

# Every helper in the library must have a test_<name> here (the scripts' version of
# the 100% function coverage gate the Rust and GDScript code have).
for fn in $(bash -c ". '$here/../lib/goldens.sh' && declare -F" | awk '{ print $3 }'); do
  if ! declare -F "test_$fn" >/dev/null; then
    echo "FAIL coverage: $fn has no test_$fn"
    failures=$((failures + 1))
  fi
done

# Run every test_* function defined above, so a new test cannot be forgotten.
for t in $(declare -F | awk '$3 ~ /^test_/ { print $3 }'); do
  "$t"
done
if [ "$failures" -gt 0 ]; then
  echo "$failures goldens helper check(s) failed"
  exit 1
fi
echo "goldens helper tests passed"

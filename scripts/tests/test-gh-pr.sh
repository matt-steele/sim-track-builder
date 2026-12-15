#!/usr/bin/env bash
# Unit tests for scripts/lib/gh-pr.sh: one test per function (NFR-10).
# Runs offline: GitHub is replaced by scripts/tests/fixtures/fake-gh.sh, which answers
# from files written here, and stack_sync runs against throwaway local repositories.
# Usage: scripts/tests/test-gh-pr.sh   (exits non-zero if any test fails)
set -uo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
work="$(mktemp -d "${TMPDIR:-/tmp}/stb-gh-pr-test.XXXXXX")"
trap 'rm -rf "$work"' EXIT

export STB_GH="$here/fixtures/fake-gh.sh"
export STB_REPO=owner/repo
export FAKE_GH_DIR="$work/gh"
# shellcheck source=scripts/lib/gh-pr.sh
. "$here/../lib/gh-pr.sh"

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

# Starts each test with an empty fake GitHub that knows only the default branch.
reset_fake() {
  rm -rf "$FAKE_GH_DIR"
  mkdir -p "$FAKE_GH_DIR"
  serve GET "repos/owner/repo" '{"default_branch":"main"}'
}
# Makes the fake answer "<method> <path>" with the JSON (or text) in $3.
serve() {
  echo "$3" >"$FAKE_GH_DIR/$(echo "$1 $2" | tr -c 'A-Za-z0-9\n' '_')"
}
# Serves pull request $1: state $2, merged $3, base $4, head $5, sha $6, mergeable $7 (default true).
serve_pr() {
  serve GET "repos/owner/repo/pulls/$1" \
    "{\"number\":$1,\"state\":\"$2\",\"merged\":$3,\"base\":{\"ref\":\"$4\"},\"head\":{\"ref\":\"$5\",\"sha\":\"$6\"},\"mergeable\":${7:-true}}"
}
# Serves the check runs of commit $1 from "conclusion:id:name" arguments ("pending" for none).
serve_checks() {
  local sha=$1 runs="" spec conclusion id name
  shift
  for spec in "$@"; do
    IFS=: read -r conclusion id name <<<"$spec"
    [ "$conclusion" = pending ] && conclusion=null || conclusion="\"$conclusion\""
    runs="$runs${runs:+,}{\"id\":$id,\"name\":\"$name\",\"conclusion\":$conclusion}"
  done
  serve GET "repos/owner/repo/commits/$sha/check-runs?per_page=100" "{\"check_runs\":[$runs]}"
}
# Prints the calls the fake recorded, one per line.
calls() {
  cat "$FAKE_GH_DIR/calls.log" 2>/dev/null
}

test_stb_repo() {
  assert_eq "stb_repo override" owner/repo "$(stb_repo)"
  # Without the override it reads the origin remote, in either URL form.
  git init --quiet "$work/remote-repo"
  git -C "$work/remote-repo" remote add origin https://github.com/acme/tool.git
  assert_eq "stb_repo https" acme/tool "$(cd "$work/remote-repo" && STB_REPO='' stb_repo)"
  git -C "$work/remote-repo" remote set-url origin git@github.com:acme/tool
  assert_eq "stb_repo ssh" acme/tool "$(cd "$work/remote-repo" && STB_REPO='' stb_repo)"
  git init --quiet "$work/no-remote"
  (cd "$work/no-remote" && STB_REPO='' stb_repo 2>/dev/null)
  assert_fails "stb_repo no remote" $?
}

test_gh_api() {
  reset_fake
  serve GET "repos/owner/repo/thing" '{"a":1}'
  assert_eq "gh_api path" 1 "$(gh_api thing --jq .a)"
  assert_eq "gh_api repo root" main "$(gh_api "" --jq .default_branch)"
  gh_api missing 2>/dev/null
  assert_fails "gh_api not found" $?
}

test_default_branch() {
  reset_fake
  assert_eq "default_branch" main "$(default_branch)"
}

test_pr_fields() {
  reset_fake
  serve_pr 7 open false main feature abc123
  assert_eq "pr_fields" "open false main feature abc123 true" "$(pr_fields 7)"
  # GitHub reports mergeable as null while it is still working it out.
  serve_pr 8 open false main feature abc123 null
  assert_eq "pr_fields null mergeable" "open false main feature abc123 null" "$(pr_fields 8)"
}

test_check_lines() {
  reset_fake
  serve_checks abc "success:1:Test (ubuntu-latest)" "pending:2:Visual checks"
  assert_eq "check_lines" "$(printf 'success\t1\tTest (ubuntu-latest)\npending\t2\tVisual checks')" "$(check_lines abc)"
}

test_count_checks() {
  local lines
  lines=$(printf 'success\t1\tA\nskipped\t2\tB\nfailure\t3\tC\ncancelled\t4\tD\npending\t5\tE\nfailure\t6\tTest (macos-latest)\npending\t7\tGodot app (macos-latest)')
  assert_eq "count_checks mixed" "2 2 1" "$(echo "$lines" | count_checks)"
  assert_eq "count_checks empty" "0 0 0" "$(printf '' | count_checks)"
}

test_pr_verdict() {
  assert_eq "verdict merged" merged "$(pr_verdict closed true main main 0 0)"
  assert_eq "verdict closed" closed "$(pr_verdict closed false main main 0 0)"
  assert_eq "verdict conflict" conflict "$(pr_verdict open false main main 0 0 false)"
  assert_eq "verdict failing" failing "$(pr_verdict open false main main 1 2)"
  assert_eq "verdict waiting" waiting "$(pr_verdict open false main main 0 2)"
  assert_eq "verdict stacked" stacked "$(pr_verdict open false lower main 0 0)"
  assert_eq "verdict ready" ready "$(pr_verdict open false main main 0 0 true)"
  # An unknown (null) mergeable state must not block a green PR.
  assert_eq "verdict null mergeable" ready "$(pr_verdict open false main main 0 0 null)"
}

test_pr_status_line() {
  reset_fake
  serve_pr 7 open false main feature abc
  serve_checks abc "success:1:A" "failure:2:Test (macos-latest)"
  assert_eq "status ready" "#7 ready base=main head=feature checks=1/0/0 (pass/fail/pending)" "$(pr_status_line 7 main)"
  # A merged PR's checks are not fetched at all.
  serve_pr 6 closed true main lower def
  assert_eq "status merged" "#6 merged base=main head=lower checks=-/0/0 (pass/fail/pending)" "$(pr_status_line 6 main)"
  pr_status_line 99 main 2>/dev/null
  assert_fails "status missing PR" $?
}

test_next_action() {
  assert_has "next ready" "$(next_action 5 ready)" "merge #5"
  assert_has "next stacked" "$(next_action 5 stacked)" "retarget #5"
  assert_has "next waiting" "$(next_action 5 waiting)" "wait"
  assert_has "next failing" "$(next_action 5 failing)" "ci-failures.sh 5"
  assert_has "next conflict" "$(next_action 5 conflict)" "conflict"
  assert_has "next closed" "$(next_action 5 closed)" "ask"
}

test_stack_status() {
  local out
  reset_fake
  serve_pr 1 closed true main one s1
  serve_pr 2 open false one two s2
  serve_pr 3 open false two three s3
  serve_checks s2 "success:1:A"
  serve_checks s3 "pending:2:A"
  out=$(stack_status 1 2 3)
  assert_eq "stack_status lines" 4 "$(echo "$out" | wc -l | tr -d ' ')"
  assert_has "stack_status next" "$out" "Next: retarget #2"
  serve_pr 2 closed true main two s2
  serve_pr 3 closed true main three s3
  assert_has "stack_status all merged" "$(stack_status 1 2 3)" "Next: nothing"
  stack_status 1 42 >/dev/null 2>&1
  assert_fails "stack_status missing PR" $?
}

test_stack_retarget() {
  reset_fake
  serve_pr 1 closed true main one s1
  serve_pr 2 open false one two s2
  serve_pr 3 open false two three s3
  serve PATCH "repos/owner/repo/pulls/2" '{"base":{"ref":"main"}}'
  # A dry run reports and sends nothing.
  assert_has "retarget dry run" "$(STB_DRY_RUN=1 stack_retarget 1 2 3)" "#2 would be retargeted from one to main"
  assert_eq "retarget dry run sends nothing" "" "$(calls | grep PATCH)"
  # The real run retargets only the lowest open PR.
  assert_eq "retarget" "#2 retargeted from one to main" "$(stack_retarget 1 2 3)"
  assert_has "retarget sends base" "$(calls)" "field base=main"
  assert_eq "retarget leaves #3" "" "$(calls | grep 'PATCH.*pulls/3')"
  # Already on the default branch: nothing to do.
  serve_pr 2 open false main two s2
  assert_eq "retarget no-op" "#2 already targets main" "$(stack_retarget 1 2 3)"
  # A PR closed without merging stops the stack.
  serve_pr 2 closed false one two s2
  stack_retarget 1 2 3 2>/dev/null
  assert_fails "retarget closed PR" $?
  assert_has "retarget all merged" "$(stack_retarget 1)" "nothing to retarget"
}

test_stack_merge() {
  reset_fake
  serve_pr 2 open false main two s2
  serve_checks s2 "success:1:A"
  serve PUT "repos/owner/repo/pulls/2/merge" '{"merged":true,"message":"Pull Request successfully merged"}'
  assert_eq "merge ready" "Pull Request successfully merged" "$(stack_merge 2)"
  assert_has "merge method" "$(calls)" "field merge_method=merge"
  # Red, pending, stacked and conflicting PRs are all refused without a merge call.
  reset_fake
  serve_pr 3 open false main three s3
  serve_checks s3 "failure:1:A"
  stack_merge 3 2>/dev/null
  assert_fails "merge failing" $?
  serve_pr 4 open false three four s4
  serve_checks s4 "success:1:A"
  stack_merge 4 2>/dev/null
  assert_fails "merge stacked" $?
  assert_eq "merge refused sends nothing" "" "$(calls | grep PUT)"
}

test_stack_sync() {
  local repo="$work/sync" origin="$work/sync-origin.git"
  # A small repository with a bare remote and a stack of three branches.
  git init --quiet --bare "$origin"
  git init --quiet -b main "$repo"
  (
    cd "$repo" || exit 1
    git config user.email test@example.com
    git config user.name Test
    git remote add origin "$origin"
    echo base >base.txt && git add . && git commit --quiet -m base
    git checkout --quiet -b one && git checkout --quiet -b two && git checkout --quiet -b three
    git push --quiet origin one two three
    # A fix lands on the bottom branch only.
    git checkout --quiet one && echo fix >fix.txt && git add . && git commit --quiet -m fix
    stack_sync one two three >/dev/null
  ) 2>/dev/null
  assert_eq "sync ok" 0 $?
  assert_eq "sync reaches top (pushed)" fix "$(git -C "$origin" show three:fix.txt 2>/dev/null)"
  assert_eq "sync returns to start" one "$(git -C "$repo" rev-parse --abbrev-ref HEAD)"
  # A conflict stops the sync with a failure.
  (
    cd "$repo" || exit 1
    echo lower >base.txt && git commit --quiet -am lower
    git checkout --quiet two && echo upper >base.txt && git commit --quiet -am upper
    git checkout --quiet one
    stack_sync one two
  ) >/dev/null 2>&1
  assert_fails "sync conflict" $?
}

test_log_excerpt() {
  local log="$work/job.log"
  printf '2026-01-01T00:00:00.0000000Z line %s\n' 1 2 3 >"$log"
  printf '2026-01-01T00:00:01.0000000Z ##[error]boom\n2026-01-01T00:00:02.0000000Z after\n' >>"$log"
  assert_eq "excerpt up to error" "$(printf 'line 3\n##[error]boom')" "$(log_excerpt "$log" 2)"
  # With no error marker the tail is shown.
  printf 'a\nb\nc\n' >"$log"
  assert_eq "excerpt tail" "$(printf 'b\nc')" "$(log_excerpt "$log" 2)"
  assert_eq "excerpt default length" 3 "$(log_excerpt "$log" | wc -l | tr -d ' ')"
}

test_failed_check_logs() {
  local out
  reset_fake
  serve_checks abc "success:1:Good" "failure:2:Bad" "failure:3:Test (macos-latest)" "failure:4:NoLog"
  serve GET "repos/owner/repo/actions/jobs/2/logs" "2026-01-01T00:00:00.0Z ##[error]it broke"
  out=$(failed_check_logs abc)
  assert_has "failed logs name" "$out" "== Bad (failure) =="
  assert_has "failed logs excerpt" "$out" "##[error]it broke"
  assert_has "failed logs missing log" "$out" "(no log available for job 4)"
  assert_eq "failed logs skip optional" "" "$(echo "$out" | grep macos)"
  serve_checks ok "success:1:Good"
  assert_eq "failed logs none" "no failed required checks" "$(failed_check_logs ok)"
}

test_compose_pr_body() {
  echo "What changed." >"$work/body.md"
  assert_eq "body all parts" "$(printf 'HEAD\n\n**Done when:** it works\n\nMerge after #4.\n\nWhat changed.\n\nFOOT')" \
    "$(compose_pr_body HEAD "it works" 4 "$work/body.md" FOOT)"
  assert_eq "body bare" "What changed." "$(compose_pr_body "" "" "" "$work/body.md" "")"
}

test_open_pr() {
  reset_fake
  echo body >"$work/body.md"
  serve POST "repos/owner/repo/pulls" '{"number":12,"html_url":"https://example.test/pull/12"}'
  # The assignee and review calls have no fixtures, so they fail: that must not matter.
  assert_eq "open_pr" "#12 https://example.test/pull/12" "$(open_pr main feature "A title" "$work/body.md" someone)"
  assert_has "open_pr title" "$(calls)" "field title=A title"
  assert_has "open_pr assigns" "$(calls)" "POST repos/owner/repo/issues/12/assignees"
  assert_has "open_pr asks review" "$(calls)" "POST repos/owner/repo/pulls/12/requested_reviewers"
  reset_fake
  open_pr main feature "A title" "$work/body.md" 2>/dev/null
  assert_fails "open_pr refused" $?
}

# Every helper in the library must have a test_<name> here (the scripts' version of
# the 100% function coverage gate the Rust and GDScript code have).
for fn in $(bash -c ". '$here/../lib/gh-pr.sh' && declare -F" | awk '{ print $3 }'); do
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
  echo "$failures pull request helper check(s) failed"
  exit 1
fi
echo "pull request helper tests passed"

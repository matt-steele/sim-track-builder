#!/usr/bin/env bash
# One command for the stacked pull request chores threads used to do by hand with
# several REST calls each. PR numbers and branches are always given bottom first.
# Usage: scripts/pr-stack.sh status <pr>...     one line per PR, then the next action
#        scripts/pr-stack.sh retarget <pr>...   point the lowest open PR at the default branch
#        scripts/pr-stack.sh merge <pr>         merge commit, only if green and on the default branch
#        scripts/pr-stack.sh sync <branch>...   merge each branch into the one above it and push
# Options (environment): STB_DRY_RUN=1 makes retarget only report; STB_REPO=owner/name.
set -euo pipefail
# shellcheck source=scripts/lib/gh-pr.sh
. "$(dirname "$0")/lib/gh-pr.sh"

usage="usage: $0 status|retarget <pr>... | merge <pr> | sync <branch>..."
command=${1:?$usage}
shift
[ "$#" -gt 0 ] || { echo "$usage" >&2; exit 2; }
case "$command" in
  status) stack_status "$@" ;;
  retarget) stack_retarget "$@" ;;
  merge) stack_merge "$1" ;;
  sync) stack_sync "$@" ;;
  *) echo "$usage" >&2; exit 2 ;;
esac

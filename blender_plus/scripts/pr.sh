#!/usr/bin/env bash
# Pull request chores over GitHub's REST API; one line per PR, refusals say why.
#   scripts/pr.sh open --title "<Feature>: <outcome> (N/M): <what>" --body body.md
#                 [--base main] [--done-when "..."] [--after N] [--assignee LOGIN]
#   scripts/pr.sh status <pr>...      checks, base, conflicts and the next action
#   scripts/pr.sh merge <pr>          reviewer only: merge commit pinned to the head,
#                                     refused unless green, on main and conflict-free
#   scripts/pr.sh merged-since <pr>   reviewer's count since its last handoff PR
set -euo pipefail
cd "$(dirname "$0")/.."
action="${1:-}"
shift || true
case "$action" in
  open) exec "${PYTHON:-python}" -m stb_plus.chores pr-open "$@" ;;
  status|merge) exec "${PYTHON:-python}" -m stb_plus.chores "pr-$action" "$@" ;;
  merged-since) exec "${PYTHON:-python}" -m stb_plus.chores merged-since "$@" ;;
  *) echo "usage: scripts/pr.sh open|status|merge|merged-since ..." >&2; exit 2 ;;
esac

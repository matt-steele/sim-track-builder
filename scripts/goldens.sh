#!/usr/bin/env bash
# Visual check goldens, made on CI's runner only (never render goldens locally).
#   scripts/goldens.sh request <pr>   start the "Visual goldens" workflow for PR <pr>
#   scripts/goldens.sh adopt <pr>     copy the goldens CI pushed to goldens/pr-<pr> into
#                                     tests/visual/goldens/ on this branch (look at them,
#                                     then commit and push yourself)
# The workflow takes about as long as the Blender build (a few minutes).
set -euo pipefail
cd "$(dirname "$0")/.."
GOLDENS="tests/visual/goldens"
WORKFLOW="visual-goldens.yml"
action="${1:-}" pr="${2:-}"
if [[ ! "$pr" =~ ^[0-9]+$ ]] || [[ "$action" != request && "$action" != adopt ]]; then
  echo "usage: scripts/goldens.sh request|adopt <pr number>" >&2
  exit 2
fi
repo="$(git remote get-url origin | sed -E 's#(.*github\.com[:/])##; s#\.git$##; s#^.*/git/##')"
case "$action" in
  request)
    gh api -X POST "repos/$repo/actions/workflows/$WORKFLOW/dispatches" \
      -f ref=main -f "inputs[pr]=$pr"
    echo "requested goldens for PR $pr; adopt in a few minutes: scripts/goldens.sh adopt $pr"
    ;;
  adopt)
    git fetch -q origin "goldens/pr-$pr"
    git checkout FETCH_HEAD -- "$GOLDENS"
    git status --short -- "$GOLDENS"
    echo "look at the pictures in $GOLDENS, then commit and push"
    ;;
esac

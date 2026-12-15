#!/usr/bin/env bash
# Opens a pull request for the current (already pushed) branch with the body parts in
# the project's fixed order, so none is forgotten: attribution header, "Done when",
# "Merge after #N", the description, then the session footer. Also assigns the PR and
# requests a review. Prints "#N url".
# Usage: scripts/open-pr.sh --base <branch> --title <title> --body <file>
#                           [--done-when <text>] [--after <pr number>]
# Environment: STB_PR_HEADER   attribution lines that must start the body (thread specific,
#                              so never stored in this public repository)
#              STB_PR_FOOTER   generated-by lines that end the body
#              STB_PR_ASSIGNEE GitHub login to assign and ask for a review
#              STB_REPO        owner/name, when origin is not the GitHub remote
set -euo pipefail
# shellcheck source=scripts/lib/gh-pr.sh
. "$(dirname "$0")/lib/gh-pr.sh"

usage="usage: $0 --base <branch> --title <title> --body <file> [--done-when <text>] [--after <pr>]"
base="" title="" body="" done_when="" after=""
while [ "$#" -gt 0 ]; do
  case "$1" in
    --base) base=${2:?$usage} ;;
    --title) title=${2:?$usage} ;;
    --body) body=${2:?$usage} ;;
    --done-when) done_when=${2:?$usage} ;;
    --after) after=${2:?$usage} ;;
    *) echo "$usage" >&2; exit 2 ;;
  esac
  shift 2
done
[ -n "$base" ] && [ -n "$title" ] && [ -f "$body" ] || { echo "$usage" >&2; exit 2; }

# Build the whole body in a temporary file that is always cleaned up.
full="$(mktemp "${TMPDIR:-/tmp}/stb-pr-body.XXXXXX")"
trap 'rm -f "$full"' EXIT
compose_pr_body "${STB_PR_HEADER:-}" "$done_when" "$after" "$body" "${STB_PR_FOOTER:-}" >"$full"
open_pr "$base" "$(git rev-parse --abbrev-ref HEAD)" "$title" "$full" "${STB_PR_ASSIGNEE:-}"

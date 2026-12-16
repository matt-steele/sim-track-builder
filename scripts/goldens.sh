#!/usr/bin/env bash
# Takes visual goldens from CI, their only source, in two steps:
#   scripts/goldens.sh request <pr>   CI renders the goldens from the PR's head commit
#   scripts/goldens.sh adopt <pr>     about 10 minutes later: take CI's commit onto this branch
# Then push the branch as usual. The push must be yours: GitHub does not run a pull
# request's required checks for a commit pushed by the workflow itself.
set -euo pipefail
# Work from the repository root, where the libraries and the git checkout are.
cd "$(dirname "$0")/.."
# shellcheck source=scripts/lib/gh-pr.sh
. scripts/lib/gh-pr.sh
# shellcheck source=scripts/lib/goldens.sh
. scripts/lib/goldens.sh

usage="usage: $0 request <pr> | adopt <pr>"
case "${1:-}" in
  request) goldens_request "${2:?$usage}" ;;
  adopt) goldens_adopt "${2:?$usage}" ;;
  *) echo "$usage" >&2; exit 2 ;;
esac

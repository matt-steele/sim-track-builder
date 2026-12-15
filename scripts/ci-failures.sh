#!/usr/bin/env bash
# Shows why a pull request's CI is red without reading whole logs: for each failed
# required check, its name and the log lines leading up to the first error.
# Usage: scripts/ci-failures.sh <pr number>
# Options (environment): STB_LOG_LINES=<n> lines per check (default 40); STB_REPO=owner/name.
set -euo pipefail
# shellcheck source=scripts/lib/gh-pr.sh
. "$(dirname "$0")/lib/gh-pr.sh"

number=${1:?usage: $0 <pr number>}
# The checks belong to the PR's newest commit.
sha=$(gh_api "pulls/$number" --jq .head.sha)
failed_check_logs "$sha"

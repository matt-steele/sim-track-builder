#!/usr/bin/env bash
# Prints the rules every task follows, then only the log lines about your topic.
#   scripts/context.sh               the rules and an index of the log
#   scripts/context.sh kn5 schema    the rules plus log lines mentioning any word
set -euo pipefail
cd "$(dirname "$0")/.."
cat CLAUDE.md
echo
echo "## Log files"
find log -name '*.md' | sort
for word in "$@"; do
  echo
  echo "## Log lines mentioning: $word"
  grep -rin --include='*.md' -- "$word" log docs/DECISIONS.md 2>/dev/null || echo "(none)"
done

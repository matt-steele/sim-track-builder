#!/usr/bin/env bash
# Prints the part of the claude_log handoff a task needs, instead of reading all of it:
# the short rules that apply to every task, then only the status entries, decisions and
# notes that mention the task's words.
# Usage: scripts/context.sh                 the rules, then an index of every status entry
#        scripts/context.sh <word>...       the rules, then what mentions any of the words
#        scripts/context.sh --no-rules ...  the same without the rules (already read)
# Example: scripts/context.sh kerb T-020
set -euo pipefail
# shellcheck source=scripts/lib/context.sh
. "$(dirname "$0")/lib/context.sh"

project="$CONTEXT_DIR/PROJECT_CONTEXT.md"
rules=1
if [ "${1:-}" = --no-rules ]; then
  rules=0
  shift
fi
[ "$rules" -eq 0 ] || context_essentials "$project"

# With no words there is nothing to pick, so list what exists.
if [ "$#" -eq 0 ]; then
  echo "## Status entries (ask for one in full: scripts/context.sh --no-rules <word>)"
  context_titles "$project"
  echo
  echo "## Slice notes (claude_log/slices)"
  context_note_titles "$CONTEXT_DIR"
  exit 0
fi

echo "## Status entries mentioning: $*"
context_status "$project" "$@"
context_notes "$CONTEXT_DIR" "$@"
echo
echo "## Decisions mentioning: $*"
context_slice_decisions "$CONTEXT_DIR" "$@"
echo
echo "## Older decisions (DECISIONS.md, frozen) mentioning: $*"
context_decisions "$CONTEXT_DIR/DECISIONS.md" "$@"
echo
echo "## Notes to read if relevant"
context_files "$CONTEXT_DIR" "$@"

#!/usr/bin/env bash
# Orients a task without reading whole logs. Start with CLAUDE.md, REQUIREMENTS.md and
# docs/ARCHITECTURE.md; this prints the requirement lines that mention the task's words,
# then the older notes in claude_log/archive (frozen history) that mention them.
# Usage: scripts/context.sh                 the reading list, then an index of the archive
#        scripts/context.sh <word>...       requirement lines and archive notes with the words
#        scripts/context.sh --no-rules ...  the same without the reading list (already read)
# Example: scripts/context.sh kerb TP-FR-45
set -euo pipefail
# shellcheck source=scripts/lib/context.sh
. "$(dirname "$0")/lib/context.sh"

project="$CONTEXT_DIR/PROJECT_CONTEXT.md"
rules=1
if [ "${1:-}" = --no-rules ]; then
  rules=0
  shift
fi
if [ "$rules" -eq 1 ]; then
  echo "Read first: CLAUDE.md, REQUIREMENTS.md (the requirement ids), docs/ARCHITECTURE.md."
  echo "Older history (frozen): claude_log/archive/. Open work: GitHub Issues."
  echo
fi

# With no words there is nothing to pick, so list what exists.
if [ "$#" -eq 0 ]; then
  echo "## Archive status entries (ask for one in full: scripts/context.sh --no-rules <word>)"
  context_titles "$project"
  echo
  echo "## Slice notes (claude_log/archive/slices)"
  context_note_titles "$CONTEXT_DIR"
  exit 0
fi

echo "## Requirements mentioning: $*"
context_requirements "$CONTEXT_REQUIREMENTS_FILE" "$@"
echo
echo "## Archive status entries mentioning: $*"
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

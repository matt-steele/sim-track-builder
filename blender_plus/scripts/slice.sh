#!/usr/bin/env bash
# Slice chores (names, notes, decisions); see `python -m stb_plus.chores --help`.
#   scripts/slice.sh check "<Feature>: <outcome>"              print the slug or refuse
#   scripts/slice.sh new "<Feature>: <outcome>" "<done when>" "<tickets>"
#                                                              create log/slices/<slug>.md
#   scripts/slice.sh decision "<Feature>: <outcome>" "<choice>.** <alternatives, why>"
#                                                              dated bullet in docs/decisions/<slug>.md
#   scripts/slice.sh decisions                                  list the decision files
set -euo pipefail
cd "$(dirname "$0")/.."
action="${1:-}"
shift || true
case "$action" in
  check) exec "${PYTHON:-python}" -m stb_plus.chores slice-check "$@" ;;
  new) exec "${PYTHON:-python}" -m stb_plus.chores slice-new "$@" ;;
  decisions) exec "${PYTHON:-python}" -m stb_plus.chores decisions ;;
  decision) exec "${PYTHON:-python}" -m stb_plus.chores decision "$@" ;;
  *) echo "usage: scripts/slice.sh check|new|decision|decisions ..." >&2; exit 2 ;;
esac

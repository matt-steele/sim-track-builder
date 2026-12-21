#!/usr/bin/env bash
# Names a slice the way people talk about the product, and starts its note.
# A slice is "<Feature>: <outcome>", with the feature taken from claude_log/archive/features.txt.
# The same name goes in the tracker's Slice column, the thread, the note's file name and
# every PR title of the slice: "<Feature>: <outcome> (N/M): <what this PR does>".
# Usage: scripts/slice.sh features                      list the features
#        scripts/slice.sh check "<Feature>: <outcome>"  validate a name; print its note path and PR title form
#        scripts/slice.sh new "<Feature>: <outcome>" "<done when>" ["<ticket ids>"]
#                                                       create the slice's note from the form
#        scripts/slice.sh decision "<Feature>: <outcome>" "<choice>.** Alternatives: ... Why: ..."
#                                                       log a reversible choice in the slice's own file
set -euo pipefail
# Work from the repository root so the paths printed are the ones to commit.
cd "$(dirname "$0")/.."
export SLICE_LOG_DIR="${SLICE_LOG_DIR:-claude_log/archive}"
# shellcheck source=scripts/lib/slice.sh
. scripts/lib/slice.sh

usage="usage: $0 features | check \"<Feature>: <outcome>\" | new \"<Feature>: <outcome>\" \"<done when>\" [\"<tickets>\"] | decision \"<Feature>: <outcome>\" \"<text>\""
case "${1:-}" in
  features) slice_features ;;
  check)
    name=${2:?$usage}
    slice_check "$name"
    echo "note:     $(slice_note_path "$name")"
    echo "PR title: $name (N/M): <what this PR does>"
    ;;
  new) slice_new_note "${2:?$usage}" "${3:?$usage}" "${4:-}" ;;
  decision) slice_decision "${2:?$usage}" "${3:?$usage}" ;;
  *) echo "$usage" >&2; exit 2 ;;
esac

#!/usr/bin/env bash
# Helpers for naming slices the way people talk about the product. A slice is named
# "<Feature>: <outcome>", where the feature comes from claude_log/archive/features.txt, so the
# same words appear in the tracker, the slice note, the thread and the PR titles.
# Sourced by scripts/slice.sh and scripts/tests/test-slice.sh.

# The handoff folder, the feature list in it, and where slice notes and their form live.
SLICE_LOG_DIR="${SLICE_LOG_DIR:-$(dirname "${BASH_SOURCE[0]}")/../../claude_log/archive}"
SLICE_FEATURES_FILE="${SLICE_FEATURES_FILE:-$SLICE_LOG_DIR/features.txt}"
SLICE_NOTES_SUBDIR=slices
SLICE_TEMPLATE=TEMPLATE.md
# Where each slice logs its reversible choices: one file per slice, so slices running side
# by side never edit the same file (the shared DECISIONS.md conflicted in 40 catch-up merges).
SLICE_DECISIONS_SUBDIR=decisions
# What separates the feature from the outcome in a slice name.
SLICE_SEPARATOR=': '
# The longest slice name allowed, so it still fits in a PR title with "(N/M): <what>".
SLICE_MAX_LENGTH=60

# Prints the feature names, one per line, without comments or blank lines.
slice_features() {
  grep -vE '^[[:space:]]*(#|$)' "$SLICE_FEATURES_FILE"
}

# Prints the feature part of slice name $1 (the text before the first ": ").
slice_feature() {
  case "$1" in
    *"$SLICE_SEPARATOR"*) echo "${1%%"$SLICE_SEPARATOR"*}" ;;
    *) return 1 ;;
  esac
}

# Checks that $1 is a well-formed slice name: "<known feature>: <outcome>", within the
# length limit. Says what is wrong on stderr and fails otherwise.
slice_check() {
  local name=$1 feature outcome
  if ! feature=$(slice_feature "$name"); then
    echo "slice name must be '<Feature>: <outcome>', for example 'Pit lane: reverse direction'" >&2
    return 1
  fi
  outcome=${name#*"$SLICE_SEPARATOR"}
  if ! slice_features | grep -qxF -- "$feature"; then
    echo "'$feature' is not a feature in $SLICE_FEATURES_FILE (scripts/slice.sh features lists them)" >&2
    return 1
  fi
  if [ -z "${outcome// /}" ]; then
    echo "slice name needs an outcome after '$feature: '" >&2
    return 1
  fi
  if [ "${#name}" -gt "$SLICE_MAX_LENGTH" ]; then
    echo "slice name is ${#name} characters; keep it to $SLICE_MAX_LENGTH" >&2
    return 1
  fi
}

# Prints slice name $1 as a file-name slug: lower case, with each run of other
# characters turned into one hyphen ("Pit lane: reverse direction" -> "pit-lane-reverse-direction").
slice_slug() {
  echo "$1" | tr '[:upper:]' '[:lower:]' | sed -E 's/[^a-z0-9]+/-/g; s/^-+//; s/-+$//'
}

# Prints the path of the note for slice name $1.
slice_note_path() {
  echo "$SLICE_LOG_DIR/$SLICE_NOTES_SUBDIR/$(slice_slug "$1").md"
}

# Prints the path of the decisions file for slice name $1.
slice_decisions_path() {
  echo "$SLICE_LOG_DIR/$SLICE_DECISIONS_SUBDIR/$(slice_slug "$1").md"
}

# Appends decision $2 ("<the choice>.** Alternatives: ... Why: ...") to slice $1's decisions
# file as a dated bullet, creating the file with the slice's name as its heading, and prints
# the file's path. The date is today's (UTC), or SLICE_TODAY when set. Refuses a bad name.
slice_decision() {
  local name=$1 text=$2 file
  slice_check "$name" || return 1
  if [ -z "${text// /}" ]; then
    echo "a decision needs its text" >&2
    return 1
  fi
  file=$(slice_decisions_path "$name")
  # A new file starts with the slice's name, so context.sh shows where a choice came from.
  if [ ! -e "$file" ]; then
    mkdir -p "$(dirname "$file")"
    printf '# %s\n\n' "$name" >"$file"
  fi
  printf -- '- **%s: %s\n' "${SLICE_TODAY:-$(date -u +%F)}" "$text" >>"$file"
  echo "$file"
}

# Creates the note for slice $1 from the form, with its name, "done when" line $2 and
# ticket ids $3 (may be empty) filled in, and prints the note's path. Refuses a
# malformed name and never overwrites an existing note.
slice_new_note() {
  local name=$1 done_when=$2 tickets=${3:-} note title
  slice_check "$name" || return 1
  note=$(slice_note_path "$name")
  if [ -e "$note" ]; then
    echo "$note already exists" >&2
    return 1
  fi
  title="$name${tickets:+ ($tickets)}"
  # Fill the form's first two fields; the rest is written as the slice goes on.
  awk -v title="$title" -v done_when="$done_when" '
    NR == 1 { print "# " title; next }
    /^\*\*Done when:\*\*/ { print "**Done when:** " done_when; next }
    { print }' "$SLICE_LOG_DIR/$SLICE_NOTES_SUBDIR/$SLICE_TEMPLATE" >"$note"
  echo "$note"
}

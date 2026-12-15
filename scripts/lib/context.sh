#!/usr/bin/env bash
# Helpers that cut the claude_log handoff down to what one task needs, so a new thread
# reads a few kilobytes instead of the whole log. Sourced by scripts/context.sh and
# scripts/tests/test-context.sh.

# The handoff folder, and the heading that starts the long per-feature part of
# PROJECT_CONTEXT.md (everything above it is short and applies to every task).
CONTEXT_DIR="${CONTEXT_DIR:-$(dirname "${BASH_SOURCE[0]}")/../../claude_log}"
CONTEXT_STATUS_HEADING='## Status'
# How much of a status entry context_titles shows, in characters.
CONTEXT_TITLE_WIDTH=110

# Prints the part of project context file $1 every task needs: everything above the
# Status section (goal, architecture, links, standards, process).
context_essentials() {
  awk -v stop="$CONTEXT_STATUS_HEADING" 'index($0, stop) == 1 { exit } { print }' "$1"
}

# Prints the entries (top-level bullets, with their sub-bullets) of the Status section
# of file $1 that mention any of the words after it, ignoring case.
context_status() {
  local file=$1
  shift
  awk -v start="$CONTEXT_STATUS_HEADING" -v words="$(printf '%s\n' "$@")" '
    # Print the entry collected so far if any of the words is in it.
    function flush(   i, n, list) {
      n = split(words, list, "\n")
      for (i = 1; i <= n; i++) {
        if (list[i] != "" && index(tolower(entry), tolower(list[i]))) { printf "%s", entry; break }
      }
      entry = ""
    }
    index($0, start) == 1 { inside = 1; next }
    inside && /^## / { flush(); inside = 0 }
    !inside { next }
    /^- / { flush() }
    { entry = entry $0 "\n" }
    END { flush() }' "$file"
}

# Prints the start of every Status entry of file $1, one per line, as an index of what
# exists (ask for an entry in full with its words).
context_titles() {
  awk -v start="$CONTEXT_STATUS_HEADING" -v width="$CONTEXT_TITLE_WIDTH" '
    index($0, start) == 1 { inside = 1; next }
    inside && /^## / { inside = 0 }
    inside && /^- / { print substr($0, 1, width) (length($0) > width ? "..." : "") }' "$1"
}

# Prints the sections ("## " headings and their text) of decision log $1 whose heading or
# text mentions any of the words after it, ignoring case.
context_decisions() {
  local file=$1
  shift
  awk -v words="$(printf '%s\n' "$@")" '
    function flush(   i, n, list) {
      n = split(words, list, "\n")
      for (i = 1; i <= n; i++) {
        if (heading && list[i] != "" && index(tolower(section), tolower(list[i]))) { printf "%s", section; break }
      }
      section = ""
    }
    /^## / { flush(); heading = 1 }
    { section = section $0 "\n" }
    END { flush() }' "$file"
}

# Prints the paths of the per-feature notes (decisions/, designs/, spikes/ under folder
# $1) whose name or text mentions any of the words after it, ignoring case, sorted.
context_files() {
  local dir=$1 word
  shift
  for word in "$@"; do
    grep -rilF --include='*.md' -- "$word" "$dir/decisions" "$dir/designs" "$dir/spikes" 2>/dev/null
    find "$dir/decisions" "$dir/designs" "$dir/spikes" -iname "*$word*.md" 2>/dev/null
  done | sort -u
}

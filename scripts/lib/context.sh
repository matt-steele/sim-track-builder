#!/usr/bin/env bash
# Helpers that cut the claude_log handoff down to what one task needs, so a new thread
# reads a few kilobytes instead of the whole log. Sourced by scripts/context.sh and
# scripts/tests/test-context.sh.

# The handoff folder, and the heading that starts the long per-feature part of
# PROJECT_CONTEXT.md (everything above it is short and applies to every task).
CONTEXT_DIR="${CONTEXT_DIR:-$(dirname "${BASH_SOURCE[0]}")/../../claude_log/archive}"
CONTEXT_STATUS_HEADING='## Status'
# How much of a status entry context_titles shows, in characters.
CONTEXT_TITLE_WIDTH=110
# Where each slice keeps its own status note (one file per slice, so slices running side
# by side never edit the same file), and the file there that is a form, not a note.
CONTEXT_NOTES_SUBDIR=slices
CONTEXT_NOTES_TEMPLATE=TEMPLATE.md
# The most lines shown of one decision section or one slice note. A common word matches
# dozens of long entries; showing them whole put 30 to 55 thousand tokens in the context
# of the thread, which is then re-read on every later turn. The rest stays one grep away.
CONTEXT_SECTION_BYTES=1200
# How many matching decision sections are shown (the latest ones; the log is in date order).
CONTEXT_SECTIONS_SHOWN=4
CONTEXT_NOTE_BYTES=2000
# How many matching slice notes are shown.
CONTEXT_NOTES_SHOWN=4
# Per-slice decision files: the folder, how many matching choices are shown (the most
# recently changed files first) and the most of one choice shown, in characters.
CONTEXT_DECISIONS_SUBDIR=decisions
CONTEXT_CHOICES_SHOWN=10
CONTEXT_CHOICE_CHARS=350
# How many slice notes the index (no words given) lists, the most recently changed first.
# The list grows with every slice; the older ones stay findable by word.
CONTEXT_INDEX_SHOWN=12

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

# Reads decision sections ("## " headings) on standard input and prints only the last $2,
# each cut to $1 bytes, saying how much was left out.
context_clip_sections() {
  awk -v max="$1" -v keep="$2" '
    # Store the section collected so far.
    function store() { if (text != "") { count++; body[count] = text } text = "" }
    /^## / { store() }
    { text = text $0 "\n" }
    END {
      store()
      first = count > keep ? count - keep + 1 : 1
      if (first > 1) printf "[%d older matching sections not shown; grep DECISIONS.md]\n\n", first - 1
      for (i = first; i <= count; i++) {
        printf "%s", substr(body[i], 1, max)
        if (length(body[i]) > max) printf "\n[... cut; grep the heading in DECISIONS.md]\n"
      }
    }'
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
    END { flush() }' "$file" |
    context_clip_sections "$CONTEXT_SECTION_BYTES" "$CONTEXT_SECTIONS_SHOWN"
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

# Prints the paths of the notes in subfolder $2 (default: the slice notes) of handoff folder
# $1, sorted, without the template.
context_note_files() {
  find "$1/${2:-$CONTEXT_NOTES_SUBDIR}" -name '*.md' -not -name "$CONTEXT_NOTES_TEMPLATE" 2>/dev/null | sort
}

# Prints the notes in subfolder $2 (default: the slice notes) of handoff folder $1, the most
# recently committed first. Notes git does not know yet come first; outside a git checkout
# the order is by name.
context_recent_notes() {
  local dir=$1 sub=${2:-$CONTEXT_NOTES_SUBDIR}
  # Git lists the notes newest commit first; the files themselves follow, so a note that
  # git has never seen is kept, and each path is printed once, if it still exists.
  {
    context_note_files "$dir" "$sub" | while IFS= read -r note; do
      if ! git -C "$(dirname "$note")" ls-files --error-unmatch -- "$(basename "$note")" >/dev/null 2>&1; then
        echo "$note"
      fi
    done
    git -C "$dir" log --format= --name-only --relative -- "$sub" 2>/dev/null |
      sed "s|^|$dir/|"
    context_note_files "$dir" "$sub"
  } | awk 'NF && !seen[$0]++' | while IFS= read -r note; do
    if [ -f "$note" ] && [ "$(basename "$note")" != "$CONTEXT_NOTES_TEMPLATE" ]; then
      echo "$note"
    fi
  done
}

# Prints one index line per recent slice note under folder $1 ("<file name>: <its first
# line>"), at most CONTEXT_INDEX_SHOWN of them, and how many older ones were left out.
context_note_titles() {
  local note notes total
  notes=$(context_recent_notes "$1")
  total=$(echo "$notes" | grep -c .)
  while IFS= read -r note; do
    if [ -n "$note" ]; then
      echo "$(basename "$note"): $(head -n 1 "$note" | sed 's/^#* *//')"
    fi
  done < <(echo "$notes" | head -n "$CONTEXT_INDEX_SHOWN")
  if [ "$total" -gt "$CONTEXT_INDEX_SHOWN" ]; then
    echo "[$((total - CONTEXT_INDEX_SHOWN)) older notes not listed; scripts/context.sh <word> finds them]"
  fi
}

# Prints in full every slice note under folder $1 whose name or text mentions any of the
# words after it, ignoring case. Notes are short, so the whole note is the useful unit.
context_notes() {
  local dir=$1 note word shown=0
  shift
  while IFS= read -r note; do
    for word in "$@"; do
      if echo "$note" | grep -qiF -- "$word" || grep -qiF -- "$word" "$note"; then
        shown=$((shown + 1))
        if [ "$shown" -gt "$CONTEXT_NOTES_SHOWN" ]; then
          echo "[more matching notes not shown: $(basename "$note")]"
        else
          head -c "$CONTEXT_NOTE_BYTES" "$note"
          echo
        fi
        break
      fi
    done
  done < <(context_note_files "$dir")
}

# Prints the choices (top-level "- " bullets) in the decision files under handoff folder $1
# that mention any of the words after it, ignoring case; every choice of a file whose name
# mentions one. Newest files first, each line "<file>: <choice>", cut to
# CONTEXT_CHOICE_CHARS, at most CONTEXT_CHOICES_SHOWN, then how many were left out.
context_slice_decisions() {
  local dir=$1 file
  shift
  while IFS= read -r file; do
    [ -n "$file" ] || continue
    awk -v words="$(printf '%s\n' "$@")" -v name="$(basename "$file" .md)" -v max="$CONTEXT_CHOICE_CHARS" '
      # True if text t mentions any of the words.
      function mentions(t,   i, n, list) {
        n = split(words, list, "\n")
        for (i = 1; i <= n; i++) if (list[i] != "" && index(tolower(t), tolower(list[i]))) return 1
        return 0
      }
      /^- / && (mentions(name) || mentions($0)) {
        line = name ": " substr($0, 3)
        print substr(line, 1, max) (length(line) > max ? " [...]" : "")
      }' "$file"
  done < <(context_recent_notes "$dir" "$CONTEXT_DECISIONS_SUBDIR") |
    awk -v keep="$CONTEXT_CHOICES_SHOWN" '
      NR <= keep { print }
      END { if (NR > keep) printf "[%d more matching choices; grep claude_log/archive/decisions]\n", NR - keep }'
}

# The requirements file at the repository root, and how much of a matching line is shown.
CONTEXT_REQUIREMENTS_FILE="${CONTEXT_REQUIREMENTS_FILE:-$(dirname "${BASH_SOURCE[0]}")/../../REQUIREMENTS.md}"
CONTEXT_REQUIREMENT_CHARS=240
# How many matching requirement lines are shown.
CONTEXT_REQUIREMENTS_SHOWN=30

# Prints the lines of requirements file $1 that mention any of the words after it (for
# example a requirement id such as TP-FR-45), each cut to a readable width.
context_requirements() {
  local file=$1
  shift
  # Step 1: a missing file prints nothing, so the caller still shows the archive.
  [ -f "$file" ] || return 0
  # Step 2: keep matching lines, cut each, and cap how many are shown.
  awk -v words="$(printf '%s\n' "$@")" -v width="$CONTEXT_REQUIREMENT_CHARS" '
    BEGIN { n = split(words, list, "\n") }
    {
      for (i = 1; i <= n; i++) {
        if (list[i] != "" && index(tolower($0), tolower(list[i]))) {
          print substr($0, 1, width) (length($0) > width ? "..." : "")
          break
        }
      }
    }' "$file" | head -n "$CONTEXT_REQUIREMENTS_SHOWN"
}

#!/usr/bin/env bash
# Unit tests for scripts/lib/context.sh: one test per function (NFR-10), run against a
# small handoff folder written here, so they do not depend on the real claude_log.
# Usage: scripts/tests/test-context.sh   (exits non-zero if any test fails)
set -uo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
work="$(mktemp -d "${TMPDIR:-/tmp}/stb-context-test.XXXXXX")"
trap 'rm -rf "$work"' EXIT
# shellcheck source=scripts/lib/context.sh
. "$here/../lib/context.sh"

failures=0
# Compares two values and reports a failure with the test's name.
assert_eq() {
  if [ "$2" != "$3" ]; then
    echo "FAIL $1: expected '$2', got '$3'"
    failures=$((failures + 1))
  fi
}

# A handoff in miniature: rules, a status list with a nested entry, then a later section.
mkdir -p "$work/decisions" "$work/designs" "$work/spikes" "$work/slices"
printf '# Kerb profiles (T-200)\n\n**Status:** merged.\n' >"$work/slices/kerb-profiles.md"
printf '# Pit wall\n\nMentions ARMCO in its text.\n' >"$work/slices/pit-wall.md"
printf '# <Slice name>\n\nA form that mentions kerb and armco.\n' >"$work/slices/TEMPLATE.md"
cat >"$work/PROJECT_CONTEXT.md" <<'DOC'
# Project context

## Goal

Build it.

## Status (today)

- **Kerbs (T-020)**: kerb stretches.
- **Walls**: concrete and Armco.
- **Open follow-ups**:
  - Time Attack crashes.
  - A kerb follow-up that is nested.

## Open questions

- Not status, even though it says kerb.
DOC
cat >"$work/DECISIONS.md" <<'DOC'
# Decision log

Intro that mentions walls but is not a section.

## Kerbs slice

- Kerb width is clamped.

## Walls slice

- Armco posts every 4 m.
DOC
echo "Kerb choices." >"$work/decisions/kerbs.md"
echo "Mentions ARMCO only in its text." >"$work/designs/barriers.md"
echo "Unrelated." >"$work/spikes/other.md"

test_context_essentials() {
  assert_eq "essentials stop before status" "$(printf '# Project context\n\n## Goal\n\nBuild it.\n')" \
    "$(context_essentials "$work/PROJECT_CONTEXT.md")"
}

test_context_requirements() {
  local file="$work/REQUIREMENTS.md"
  printf '# Reqs\n- TP-FR-45 Blender only polishes.\n- TRK-1 A layout.\n' >"$file"
  assert_eq "requirements by id" "- TP-FR-45 Blender only polishes." "$(context_requirements "$file" tp-fr-45)"
  assert_eq "requirements none" "" "$(context_requirements "$file" nomatch)"
  assert_eq "requirements missing file" "" "$(context_requirements "$work/absent.md" TRK)"
}

test_context_status() {
  local file="$work/PROJECT_CONTEXT.md"
  assert_eq "status one word" "- **Walls**: concrete and Armco." "$(context_status "$file" walls)"
  # Matching ignores case, a nested bullet brings its whole entry, and later sections are not status.
  assert_eq "status nested and case" 4 "$(context_status "$file" KERB | grep -c .)"
  assert_eq "status any word" 2 "$(context_status "$file" armco t-020 | wc -l | tr -d ' ')"
  assert_eq "status no match" "" "$(context_status "$file" pitlane)"
}

test_context_titles() {
  assert_eq "titles count" 3 "$(context_titles "$work/PROJECT_CONTEXT.md" | wc -l | tr -d ' ')"
  assert_eq "titles cut long entries" "- **Ker..." "$(CONTEXT_TITLE_WIDTH=7 context_titles "$work/PROJECT_CONTEXT.md" | head -1)"
}

test_context_decisions() {
  local file="$work/DECISIONS.md"
  assert_eq "decisions by heading" "$(printf '## Kerbs slice\n\n- Kerb width is clamped.\n')" "$(context_decisions "$file" kerbs)"
  assert_eq "decisions by text" "## Walls slice" "$(context_decisions "$file" armco | head -1)"
  # The text above the first heading is never a section.
  assert_eq "decisions skip intro" 1 "$(context_decisions "$file" walls | grep -c '^## ')"
  assert_eq "decisions no match" "" "$(context_decisions "$file" pitlane)"
}

test_context_files() {
  assert_eq "files by name" "$work/decisions/kerbs.md" "$(context_files "$work" kerb)"
  assert_eq "files by text" "$work/designs/barriers.md" "$(context_files "$work" armco)"
  assert_eq "files no match" "" "$(context_files "$work" pitlane)"
}

test_context_note_files() {
  # Sorted, and the template is never a note.
  assert_eq "note files" "$(printf '%s\n' "$work/slices/kerb-profiles.md" "$work/slices/pit-wall.md")" "$(context_note_files "$work")"
  assert_eq "note files no folder" "" "$(context_note_files "$work/nowhere")"
  assert_eq "note files other folder" "" "$(context_note_files "$work" nowhere)"
}

test_context_note_titles() {
  assert_eq "note titles" "$(printf 'kerb-profiles.md: Kerb profiles (T-200)\npit-wall.md: Pit wall')" "$(context_note_titles "$work")"
  # A capped index lists the first note and says how many it left out.
  assert_eq "note titles capped" "$(printf 'kerb-profiles.md: Kerb profiles (T-200)\n[1 older notes not listed; scripts/context.sh <word> finds them]')" \
    "$(CONTEXT_INDEX_SHOWN=1 context_note_titles "$work")"
}

test_context_slice_decisions() {
  local out
  mkdir -p "$work/decisions"
  printf '# Kerbs: profiles\n\n- **2026-12-18: Red and white.** Why: AC look.\n- **2026-12-18: Armco later.**\n' >"$work/decisions/kerbs-profiles.md"
  printf '# Pit wall\n\n- **2026-12-18: Concrete wall.**\n- **2026-12-18: Kerb at the exit.**\n' >"$work/decisions/pit-wall.md"
  # A file named for the word shows every choice; another shows only the matching ones.
  out=$(context_slice_decisions "$work" kerb)
  assert_eq "choices by name and text" "$(printf 'kerbs-profiles: **2026-12-18: Red and white.** Why: AC look.\nkerbs-profiles: **2026-12-18: Armco later.**\npit-wall: **2026-12-18: Kerb at the exit.**')" "$out"
  assert_eq "choices no match" "" "$(context_slice_decisions "$work" tunnel)"
  assert_eq "choices cut" "pit-wall: **2026 [...]" "$(CONTEXT_CHOICE_CHARS=16 context_slice_decisions "$work" concrete)"
  assert_eq "choices capped" "[2 more matching choices; grep claude_log/archive/decisions]" "$(CONTEXT_CHOICES_SHOWN=1 context_slice_decisions "$work" kerb | tail -1)"
  rm -r "$work/decisions"
}

test_context_recent_notes() {
  local repo="$work/recent"
  # Outside git the order is by name.
  assert_eq "recent notes no git" "$(printf '%s\n' "$work/slices/kerb-profiles.md" "$work/slices/pit-wall.md")" "$(context_recent_notes "$work")"
  # In a checkout the newest commit comes first, and a note git has not seen before that.
  mkdir -p "$repo/slices"
  (
    cd "$repo" || exit 1
    git init --quiet -b main .
    git config user.email test@example.com
    git config user.name Test
    echo '# A' >slices/a.md && echo '# B' >slices/b.md && echo form >slices/TEMPLATE.md
    git add . && git commit --quiet -m one
    echo more >>slices/a.md && git commit --quiet -am two
    echo '# C' >slices/c.md
  )
  assert_eq "recent notes git" "$(printf '%s\n' "$repo/slices/c.md" "$repo/slices/a.md" "$repo/slices/b.md")" "$(context_recent_notes "$repo")"
}

test_context_notes() {
  assert_eq "notes by name" "# Kerb profiles (T-200)" "$(context_notes "$work" kerb | head -1)"
  assert_eq "notes by text" "# Pit wall" "$(context_notes "$work" armco | head -1)"
  # A note that matches two words is printed once.
  assert_eq "notes once" 1 "$(context_notes "$work" kerb t-200 | grep -c '^# ')"
  assert_eq "notes no match" "" "$(context_notes "$work" pitlane)"
}

test_context_clip_sections() {
  local input out
  input=$(printf '## One\naaaaaaaaaa\n## Two\nbbbbbbbbbb\n## Three\ncc\n')
  # Only the last two sections are kept, and the older one is counted.
  out=$(context_clip_sections 100 2 <<<"$input")
  assert_eq "clip keeps latest" 2 "$(grep -c '^## ' <<<"$out")"
  assert_eq "clip counts older" "[1 older matching sections not shown; grep DECISIONS.md]" "$(head -1 <<<"$out")"
  # A section longer than the byte limit is cut and says so.
  out=$(context_clip_sections 12 9 <<<"$input")
  assert_eq "clip long section" 2 "$(grep -c 'cut; grep' <<<"$out")"
}

test_context_decisions_clipped() {
  local out
  out=$(CONTEXT_SECTIONS_SHOWN=1 context_decisions "$work/DECISIONS.md" slice)
  assert_eq "decisions show latest only" "## Walls slice" "$(grep '^## ' <<<"$out")"
}

test_context_notes_clipped() {
  assert_eq "notes cut by size" "# Kerb p" "$(CONTEXT_NOTE_BYTES=8 context_notes "$work" kerb | head -1)"
  assert_eq "notes cap count" "1" "$(CONTEXT_NOTES_SHOWN=1 context_notes "$work" kerb armco | grep -c 'more matching notes')"
}

# Every helper in the library must have a test_<name> here (the scripts' version of
# the 100% function coverage gate the Rust and GDScript code have).
for fn in $(bash -c ". '$here/../lib/context.sh' && declare -F" | awk '{ print $3 }'); do
  if ! declare -F "test_$fn" >/dev/null; then
    echo "FAIL coverage: $fn has no test_$fn"
    failures=$((failures + 1))
  fi
done

# Run every test_* function defined above, so a new test cannot be forgotten.
for t in $(declare -F | awk '$3 ~ /^test_/ { print $3 }'); do
  "$t"
done
if [ "$failures" -gt 0 ]; then
  echo "$failures context helper check(s) failed"
  exit 1
fi
echo "context helper tests passed"

# Dev tooling: leaner threads and CI (none; process review)

**Done when:** a notes-only PR skips the Rust jobs, a thread's first context read is about half its old size, and no slice needs a wrap-up PR

**Status:** merged with its PR (the slice's only PR)

## What exists now

- `scripts/changed-areas.sh --rust` (`rust_needed` in `scripts/lib/areas.sh`) says whether the Rust
  workflow must run; `rust.yml`'s `changes` job gates every job on it.
- `scripts/context.sh` prints the slimmer rules from `PROJECT_CONTEXT.md` and an index of the 12 most
  recently changed slice notes (`context_recent_notes`, newest commit first).
- The slice note form has no wrap-up section; the last PR carries the final note.
- Root skills: `.claude/skills/ship-slice` (dev thread) and `.claude/skills/review-merge` (reviewer).
- Track Polish: `blender_plus/CLAUDE.md` keeps code rules only; its process docs are deprecated.

## Follow-ups

- Port Track Polish's visual check (compare with the base commit's pictures, `- [x] Changes the
  picture`) to the Godot visual check, and retire `scripts/goldens.sh` (17 golden refreshes since 15 Dec).
- Profile the slowest Rust tests (one test binary takes 110 s of the 7-minute run) and share
  their built fixtures, as Track Polish did for its Python tests.
- Move the macOS builds on main to their own workflow, so cancelled macOS jobs stop marking main red.

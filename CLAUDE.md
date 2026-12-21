# Working in this repository

Sim Track Builder (STB): a Godot 4.8 app with a Rust core that authors tracks for Formula Libre and
Assetto Corsa. The repository is public: never commit secrets, private links, thread URLs or machine details.

## Orient yourself (read these, nothing else first)

1. `REQUIREMENTS.md`: what we build and why. Every task cites requirement ids (TRK, SURF, MESH, EXP, AI, ENV,
   VIZ, PREF, NFR, TP-FR, STBG-FR). Check where a request fits before building; change an existing
   requirement rather than adding one, and ask Matt before adding a new one.
2. `docs/ARCHITECTURE.md`: layers, export pipeline, gates. `docs/CODEBASE.md` is the detailed map.
3. GitHub Issues: the open work, each with its requirement ids and Matt's original words.
4. `scripts/context.sh <word or id>`: requirement lines plus any older notes on a topic.
   `claude_log/archive/` is frozen history (decisions, slice notes, designs, `AC1_FORMAT_NOTES.md`).
   Search it, never read it whole. Binary format work: read `AC1_FORMAT_NOTES.md`.
5. Changing `blender_plus/`: read `blender_plus/CLAUDE.md`. Its old process docs are deprecated.

## Keep the context small

- Never `cat` whole logs, CI output or command output. Use `grep -n`, `sed -n`, `Read` with offset and limit,
  and `| tail -30` on builds. Do not re-read a file you just edited; re-run only what failed.
- Use the chore scripts below; they print a few lines. Run a long gate (`check-all.sh`, about 30 minutes in
  full) in the background and end the turn rather than polling it.
- After 3 CI fix loops, write a checkpoint in the slice note and ask for a fresh thread.

## Commands

| Chore | Command |
| --- | --- |
| Run the CI gates before pushing | `scripts/check-all.sh` (`--fast` while iterating, `--list` to see gates) |
| Name a slice, start its note | `scripts/slice.sh check "<Feature>: <outcome>"`, then `scripts/slice.sh new "<name>" "<done when>" "<ticket ids>"` |
| Log a reversible choice | `scripts/slice.sh decision "<name>" "<choice>.** Alternatives: ... Why: ..."` |
| Open a PR with the required body | `scripts/open-pr.sh --base <branch> --title "<Feature>: <outcome> (1/3): ..." --body body.md --done-when "..." [--after N]` |
| Stack status, sync, retarget, merge | `scripts/pr-stack.sh status\|sync\|retarget\|merge ...` |
| Why is CI red? | `scripts/ci-failures.sh <pr>` |
| Time an editor edit | `scripts/time-edit.sh <godot> [track.stbtrack]` |

Use these instead of hand-written `gh api` calls: they are tested and refuse unsafe steps.

## Rules CI enforces

- Every function has a unit test: Rust (100% function and 90% line coverage), GDScript
  (`godot/tests/unit/test_<script>.gd`), shell (`scripts/tests/test-<lib>.sh`, a `test_<function>` each).
- Doc comments on every item, step-by-step comments in bodies, functions under 50 lines, files at most
  250 code lines, clippy pedantic, `cargo fmt`. No hard-coded values: constants or config.
- Godot bridge files are named `*_api.rs` and only convert types. Logic goes in engine-free modules.
- No pictures are committed. The visual job compares against the PR's base; an intended change ticks
  `- [x] Changes the picture` in the PR body. Never skip or disable a test to get green.

## Flow for a slice

A slice is `<Feature>: <outcome>` (for example `Pit lane: reverse direction`), with a one-line "done when".

1. Check the Issue's status first; never work one marked duplicate, superseded or dropped.
2. `scripts/slice.sh new` creates the note (in `claude_log/archive/slices/`); the "done when" also tops the first PR.
3. Small stacked PRs titled `<Feature>: <outcome> (N/M): <what>`, each with "Merge after #N".
4. Run `scripts/check-all.sh`, review your own diff, open PRs with `scripts/open-pr.sh`, hand them to the reviewer.
5. Log reversible choices with `scripts/slice.sh decision`; put the final state in the last PR. Merge commits only.

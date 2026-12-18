# Working in this repository

Sim Track Builder: a Godot 4.7 app with a Rust core that authors tracks for Formula Libre
and Assetto Corsa. The repository is public: never commit secrets, private links, thread
URLs or machine details.

## Start here (do this instead of reading all of claude_log)

```sh
scripts/context.sh                 # the rules for every task, plus an index of what exists
scripts/context.sh kerb T-020      # the rules, plus only the status, decisions and notes on your topic
```

`claude_log/PROJECT_CONTEXT.md` and the frozen `DECISIONS.md` are long. Read them whole only when the
task is about the log itself. For binary format work also read `claude_log/AC1_FORMAT_NOTES.md`.

## Keep the context small (cache reads are most of our token use)

Every turn re-reads the whole conversation so far, so what enters the context early is paid
for again on every later turn. A big read near the start of a thread costs more than a big read at the end.

- Ask `scripts/context.sh` for one or two specific words (a ticket id beats `pit`). It cuts each
  decision and slice note and shows the latest matches; open a file only for the entry you need.
- Never `cat` or read whole logs, `DECISIONS.md`, `PROJECT_CONTEXT.md`, CI logs or command output.
  Use `grep -n`, `sed -n 'a,bp'`, `Read` with offset/limit, and `| tail -30` on builds and tests.
- Use the chore scripts below (`check-all.sh`, `ci-failures.sh`): they print a few lines. Do not run
  raw `cargo test` or `gh run view --log` and read the lot.
- Re-run only what failed. Do not re-read a file you just edited.
- Start a long gate (`check-all.sh`, about 30 minutes in full) with `run_in_background` and write the PR
  body and slice note meanwhile, or end the turn; do not watch it with sleeps or repeated checks.
- Do not fetch or paste screenshots and images unless the task needs to see them.
- A thread that has run a long time, or needed 3 CI fix loops, should write its slice note and hand over
  to a fresh thread (`claude_log/threads/README.md`) rather than carry its history forward.
  Standing threads keep their handoff notes in the project files, not in this repository.

## Track Polish (`blender_plus/`)

The Blender stage that polishes exports was merged in from `stb-blender_plus` on 18 Dec 2026, history kept. Read `blender_plus/CLAUDE.md` for its code rules before changing anything under it. Its process docs (`docs/PROCESS.md`, `log/`, its `pr.sh`, `slice.sh`, `context.sh` and `deliver.sh`) are deprecated: this file's flow and `claude_log/` cover it. Its gates join `scripts/check-all.sh` as the `blender` gate when its files change. The plan: File > Export runs it headless (Blender ground truth, then the kn5 package or the .stbg tool); see requirements TP-FR-41 to TP-FR-47.

## Commands (one per chore; each prints a few lines, not a log)

| Chore | Command |
| --- | --- |
| Run the CI gates before pushing | `scripts/check-all.sh` (`--fast` while iterating, `--list` to see the gates). The Godot and web gates are added by themselves when the branch changes their files. |
| Name a slice and start its note | `scripts/slice.sh check "<Feature>: <outcome>"`, then `scripts/slice.sh new "<name>" "<done when>" "<ticket ids>"` (`scripts/slice.sh features` lists the features) |
| Log a reversible choice | `scripts/slice.sh decision "<name>" "<choice>.** Alternatives: ... Why: ..."` |
| Open a PR with the required body parts | `scripts/open-pr.sh --base <branch> --title "<Feature>: <outcome> (1/3): ..." --body body.md --done-when "..." [--after N]` |
| See where a PR stack stands and what to do next | `scripts/pr-stack.sh status <pr>...` (bottom first) |
| Accept an intended visual change (goldens) | `scripts/goldens.sh request <pr>`, about 10 minutes later `scripts/goldens.sh adopt <pr>`, look at the pictures, then push |
| Time an edit in the editor (best of 10, headless) | `scripts/time-edit.sh <godot> [track.stbtrack]` |
| Why is CI red? | `scripts/ci-failures.sh <pr>` |
| Carry a fix up a stack of branches | `scripts/pr-stack.sh sync <branch>...` |
| Retarget the next PR after a merge (reviewer) | `scripts/pr-stack.sh retarget <pr>...` |
| Merge a green PR with a merge commit (reviewer) | `scripts/pr-stack.sh merge <pr>` |

Use these rather than hand-written `gh api` calls: they are tested, they ignore the
optional macOS checks, and they refuse unsafe steps (merging a red or stacked PR).

## Rules that CI enforces

- Every function has a unit test: Rust (100% function coverage, 90% lines), GDScript
  (`godot/tests/unit/test_<script>.gd`) and shell (`scripts/tests/test-<lib>.sh` has a
  `test_<function>` for each library function).
- Doc comments on every item, step-by-step comments in bodies, functions under 50 lines,
  files at most 250 code lines, clippy pedantic, `cargo fmt`. No hard-coded values.
- Godot bridge files are named `*_api.rs` and only convert types; they are exempt from
  Rust coverage by that name (`scripts/coverage.sh`). Logic goes in engine-free modules.
- Visual goldens come from CI only. Never commit locally rendered goldens. Take them with
  `scripts/goldens.sh` (see the table): CI renders to a side branch and you push the commit yourself.
  Never let a workflow push to a PR branch: GitHub holds that commit's required checks and the PR
  stays blocked. If a PR is stuck on such a commit, push your next real commit on top of it.
- Never skip or disable a test to get green.
- macOS jobs run on main and on a manual run of the Rust workflow, not on pull requests. Runs on main are never cancelled. The legacy web app's jobs are skipped unless web files changed (`scripts/changed-areas.sh`).

## Flow for a slice

Work is named Milestone > Feature > Slice > PR (`claude_log/WORK_UNITS.md`). A slice is
`<Feature>: <outcome>`, for example `Pit lane: reverse direction`, never a bare letter.

0. Check the slice's tickets in the tracker first. Never work a ticket whose Status is `Duplicate`,
   `Superseded` or `Dropped`: follow its "Duplicate of / superseded by" pointer, or stop and tell
   the coordinator (`claude_log/WORK_UNITS.md`).
1. Name the slice and state a one-line "done when": `scripts/slice.sh new "<name>" "<done when>" "<tickets>"`
   creates its note in `claude_log/slices/`. The "done when" also goes at the top of the first PR.
2. Small stacked PRs titled `<Feature>: <outcome> (N/M): <what>`, each with "Merge after #N" (the script adds it).
   A session that may push only its own branch opens one PR, with one commit per step.
3. Run `scripts/check-all.sh`, review your own diff for bugs, then open the PRs. The `ship-slice` skill
   (`.claude/skills/`) lists every command from here to the merge.
4. Log reversible choices in the slice's own file with `scripts/slice.sh decision "<name>" "<choice>.**
   Alternatives: ... Why: ..."` (writes `claude_log/decisions/<slug>.md`; `DECISIONS.md` is frozen). Keep the slice's note current in the same stack, and write
   its final state (`merged (PRs #N)`, follow-ups) in the last PR: no wrap-up PR after the merge.
   Do not add to the Status list or Changelog in `PROJECT_CONTEXT.md`.
5. Merge commits only. Branches delete themselves on merge.

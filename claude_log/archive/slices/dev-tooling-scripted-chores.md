# Dev tooling: scripted chores

**Done when:** a thread can read its context, run every CI gate, open a PR, read a stack's state and triage a red check with one tested command each, and CI calls the same scripts.

**Status:** merged (PRs #180, #183, #184, #193); kept improving in a standing thread.

## What exists now

- One script per chore, listed in the root `CLAUDE.md`: `scripts/context.sh`, `check-all.sh`, `open-pr.sh`, `pr-stack.sh`, `ci-failures.sh`, `changed-areas.sh`. Shared logic is in `scripts/lib/` (`gh-pr.sh`, `gates.sh`, `areas.sh`, `context.sh`, `coverage.sh`), each with a `scripts/tests/test-*.sh` holding one test per function. GitHub is faked in tests by `scripts/tests/fixtures/fake-gh.sh`.
- CI calls the same scripts: `lint-scripts.sh` (every script and script test, found by name) and `coverage.sh` (Godot bridges exempt by the name `*_api.rs`; prints only files with untested functions).
- CI shape: macOS jobs run on main and manual runs only; the legacy web jobs are skipped unless web files changed; runs on main are never cancelled (checked after #193: runs on main now finish, macOS included, unless GitHub has no macOS runner).
- Each slice writes its status to its own note in this folder (form: `TEMPLATE.md`), not to `PROJECT_CONTEXT.md`.
- Goldens: `scripts/goldens.sh request <pr>` has CI render them to the side branch `ci-goldens/pr-<N>`; `adopt <pr>` fast-forwards to that commit and the thread pushes it, so the PR gets normal checks (a commit pushed by the workflow itself left PRs blocked).
- Decisions: `DECISIONS.md`, section "workflow tooling".

## Follow-ups

- The Status list in `PROJECT_CONTEXT.md` is frozen history. Moving its entries into notes here is mechanical and can be done whenever no open PR edits that section.

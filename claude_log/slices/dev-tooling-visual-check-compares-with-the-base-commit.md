# Dev tooling: visual check compares with the base commit (T-264)

**Done when:** a PR's Godot visual check compares its pictures with the base commit's, ticking "Changes the picture" lets intended differences pass, and scripts/goldens.sh with the committed goldens is gone

**Status:** in progress (PR 1/1)

## What exists now

- `scripts/visual-check.sh <godot> <bin> <work> [--base <dir>] [--allow-changes]`: with `--base` it
  compares each picture with the base commit's; without it, it only draws (main's run). The control
  (wrong track under the oval's name) must always fail. Logic in `godot/visual/visual_runner.gd`.
- CI (`rust.yml`, job `visual`): main keeps its pictures (cache `visual-base-<sha>`); a PR restores
  its base commit's, or builds and draws the base itself (stacked PRs). The PR body's
  `- [x] Changes the picture` (read live, so a re-run sees it) makes differences pass.
- Gone: `scripts/goldens.sh`, `scripts/lib/goldens.sh`, its test, `refresh-visual-goldens.yml` and
  `godot/tests/golden/`. `.github/actions/visual-setup` takes a `directory`.

## Follow-ups

- The first PR's own base has no kept pictures, so its job draws the base itself (with this PR's scripts).
- Profile the slowest Rust tests; move the macOS builds on main to their own workflow (from the parent slice).

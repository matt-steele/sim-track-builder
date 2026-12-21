# Dev tooling: visual check compares with the base commit

- 2026-12-18: copy Track Polish's design: main keeps its pictures in the Actions cache keyed by
  commit, PRs compare with the base commit's. Alternatives: keep committed goldens (17 refreshes
  since 15 Dec, each a 10-minute round trip); upload main's pictures as an artifact (cloud threads
  cannot download artifacts). Why: nothing to refresh, and the check cannot drift from the code.
- 2026-12-18: a stacked PR's base (not on main) has no kept pictures, so the job builds and draws
  the base commit in a worktree. Alternative: fall back to the latest main pictures, which would
  blame a stacked PR for the PR below it.
- 2026-12-18: the "Changes the picture" box is read from the live PR body, not the event, so
  re-running the job after ticking works without a new push.
- 2026-12-18: a base from before this form is drawn with the PR's check scripts and `godot/visual`.

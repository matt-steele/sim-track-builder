# Dev tooling: GDScript unit runs exit with no leaks (T-111)

**Done when:** godot unit run reports no leaked instances or RIDs at exit and the allowlist has no leak entries

**Status:** merged (PR #381)

## What exists now

The unit run (`scripts/run-godot-tests.sh <godot> unit`) ends with no leaked instances, RIDs or
resources. The "leaks" were orphaned nodes (built but never added to the tree), whose theme
and icon textures, fonts, viewports and dummy textures then looked leaked. Fixed: `EditTable`
built a spare header row; `GlobalDialog` now frees a backdrop that never reached the window;
tests that built a panel without `setup`, a sky layer card or sun light without freeing them
now free them. `expected-engine-errors.txt` no longer allows any leak line, so a new orphan
fails the unit run. To find one: print `Node.get_orphan_node_ids()` after each test in
`run_tests.gd` and diff the classes.

## Follow-ups

- None.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.

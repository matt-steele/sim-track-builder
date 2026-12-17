# Run-off: remove painted bands

**Done when:** no band stage, --bands flag, panel option or paint code remains; service roads and other run-off surfaces build as before

**Tickets:** none.

**Stack:** 1 PR.

## What changed

Removed the painted run-off bands (green, blue/red): the stage code, `--bands`, the panel menu, the `runoff_paint_*` recipes, `kerb_triangles` and their tests. Tests of the choices and CLI updated.

## Status

## Next

Kerb colour: the pinned schema has no kerb colour field; see the thread.

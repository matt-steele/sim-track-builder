# Run-off: remove painted bands

**Done when:** no band stage, --bands flag, panel option or paint code remains; service roads and other run-off surfaces build as before

**Tickets:** none.

**Stack:** 1 PR.

## What changed

Removed the painted run-off bands (green, blue/red): the stage code, `--bands`, the panel menu, the `runoff_paint_*` recipes, `kerb_triangles` and their tests. Tests of the choices and CLI updated.

Kerb diffuse now comes from the editor's own `kerb.dds` (`build/kerb_composite.py`), with grit, a scuffed and chipped road edge and rubber streaks, replacing our painted red and white.

## Status

## Next

Look at the kerbs in Matt's AC window (wear strength and rubber amount are guesses).

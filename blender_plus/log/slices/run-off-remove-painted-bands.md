# Run-off: remove painted bands

**Done when:** no band stage, --bands flag, panel option or paint code remains; service roads and other run-off surfaces build as before; kerbs draw with the editor's own kerb texture, worn, with rubber

**Tickets:** none.

**Stack:** 1 PR.

## What changed

Removed the painted run-off bands (green, blue/red): the stage code, `--bands`, the panel menu, the `runoff_paint_*` recipes, `kerb_triangles` and their tests. Tests of the choices and CLI updated.

Kerb diffuse now comes from the editor's own `kerb.dds` (`build/kerb_composite.py`), with grit, a scuffed and chipped road edge and rubber streaks, replacing our painted red and white.

## Status

Done: bands removed (#103); kerb diffuse from the editor's `kerb.dds` with wear and rubber (#103); follow-up fixes (unreadable texture falls back, tests).

## Next

Look at the kerbs in Matt's AC window (wear strength and rubber amount are guesses).

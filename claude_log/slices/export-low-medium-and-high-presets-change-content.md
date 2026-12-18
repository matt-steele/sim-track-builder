# Export: Low, Medium and High presets change content (TP-122, TP-112)

**Done when:** Low, Medium and High export visibly different scatter, and each passes a budget measured from real exports

**Status:** merged (PR #475)

## What exists now

Each preset in `blender_plus/presets/presets.json` has a `scatterDensity` (Low 0.35, Medium 0.7, High 1.0),
parsed and checked in `presets/config.py` (`Preset.scatter_density`, above 0 and at most 1). `build/choices.py`
passes it to `placed`, which hands it to `build_scatter` and `place` in `scatter/`; it thins the same candidates,
so Low is a subset of High. On the Cholla fixture without terrain, drawn triangles are 531k, 725k and 883k.
Budgets in the file are measured from those exports (Kunos publishes no AC1 limits) and stay unconfirmed (NFR-8).
The editor passes `--preset low|medium|high` (already on `stb-plus export` and `build.sh`).

## Follow-ups

- A kn5 size row in the budget report and a road-texture budget (rest of TP-112).
- Re-measure budgets with terrain and the Blender bake once Blender can run in CI.
- NFR-8: confirm budgets on a mid-range GPU, then set `budgetsConfirmed`.

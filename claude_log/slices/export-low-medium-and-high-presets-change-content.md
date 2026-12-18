# Export: Low, Medium and High presets change content (TP-122, TP-112)

**Done when:** Low, Medium and High export visibly different scatter, and each passes a budget measured from real exports

**Status:** <in progress | merged (PRs #N, #N)>: write "merged" in the slice's last PR, so no docs PR follows the merge

## What exists now

<A few lines a later thread needs: what the feature does, where the code lives
(modules, scripts, tests), and how it is saved or exported.>

## Follow-ups

- <Anything left open, or "None".>

## State

Open PR (1/1). Added `scatterDensity` to every preset and thread it through `placed`, `build_scatter`, `place`. Budgets re-measured. Follow-ups: a `kn5` size row in the budget report and a road-texture budget (rest of TP-112); budgets measured with terrain and the Blender bake once Blender is allowed in CI; NFR-8 GPU measurement. Editor wiring flag: `--preset low|medium|high` (already exists on `stb-plus export` and `build.sh`).

# Export: environment presets reach the .stbg output

**Done when:** A .stbg exported from the Temperate, Desert, Forest or Tropical sample track renders with that environment's look in the Godot viewer

**Status:** merged (PRs #550, #551, #552, #553, #554)

## What exists now

Four environment presets, each a final `.stbtrack` plus its generator under `godot-quality/`:
Temperate (env-1, `godot-quality/env-1/v021`), Desert (env-2, `env-2/v019`), Forest (env-3,
`env-3/v015`) and Tropical (env-4, `env-4/v016`). The version-by-version history is kept in the
project files, not in the repository.

The shared engine work is in PR 550: the `lighting.post`, `water`, `ground` and `foliage` look
blocks (stbg 0.3.0, `docs/stbg/0.3.0`; intermediate schema 0.1.5), the ground shader with its
horizon fade, and the merged horizon meshes (`mesh_merger.gd`, which applies each instance's
own transform). File > Export to `.stbg` reads a preset's look from the track file's
`scenario.look` and `scenario.groundLook` extras.

## Follow-ups

- None.

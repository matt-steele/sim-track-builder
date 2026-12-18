# Ground: blended and detailed

**Done when:** the ground shows contact shade, debris rings and colour bleed round every rock, plant, prop and barrier, richer baked layer sets, and decal dressing near the road, within AC1 stock shaders and preset budgets

**Tickets:** none.

**Stack:** not opened yet.

## What changed

- PR 1: ground stamps (`terrain/stamps.py`, `build/ground_stamps.py`). Once the scatter is placed, every scatter kind with a block in the terrain pack's `stamps`, and every prop and edge mesh (`built`), stamps the terrain's and the editor's mask and macro: contact shade by covered area, and a frayed debris ring leaning to the kind's layer with its tint. Mask patches are now dominant with crisp edges. About 15 s on Cholla.

## Status

PR 1 open. Design: three tiers (layer textures, macro and mask stamps, decal dressing), approved by Matt on 18 Dec.

## Next

- PR 2: desert and forest layer sets baked from geometry in Blender, a composite detail normal shared by the four layers, lighter evening of the scans.
- PR 3: decal dressing near the road (`ksPerPixelAT_NM`, one atlas and baked normal, placed from the same footprints, LOD fade at 150 to 250 m, budget rows per preset).
- Next thread: near and far terrain materials, road-edge sediment, cliff and scree masks (from the cliff thread's `work_masks`) driving the scree layer and dressing, understory cards following the masks.
- AC test window: decals sit clean with no flicker at distance; near and far terrain seam invisible.
- Check the dark triangular patch on the right-hand hill in the Cholla chase view.

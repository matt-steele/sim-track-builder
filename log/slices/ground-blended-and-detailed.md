# Ground: blended and detailed

**Done when:** the ground shows contact shade, debris rings and colour bleed round every rock, plant, prop and barrier, richer baked layer sets, and decal dressing near the road, within AC1 stock shaders and preset budgets

**Tickets:** none.

**Stack:** #154 (1/3, stamps), PR 2 (2/3, baked layer sets). PR 3 (decals) not started: development paused by Matt on 18 Dec for the codebase merge.

## What changed

- PR 1: ground stamps (`terrain/stamps.py`, `build/ground_stamps.py`). Once the scatter is placed, every scatter kind with a block in the terrain pack's `stamps`, and every prop and edge mesh (`built`), stamps the terrain's and the editor's mask and macro: contact shade by covered area, and a frayed debris ring leaning to the kind's layer with its tint. Mask patches are now dominant with crisp edges. About 15 s on Cholla.

- PR 2: baked layer sets (`litter/`, `blender/ground_bake.py`, `scripts/assets/build_ground_pack.sh`). A terrain pack texture with a `bake` block is baked in Blender from generated stones, sticks, flakes and clumps lying on a Poly Haven scan's colour and relief: diffuse colour, occlusion as a cavity shade, and the normal (the build's high-to-low bake). Desert: pavement, crusted wash with cracks, twig and stone litter, dark scree, and a pebble and twig detail normal. Temperate: needle, leaf and moss litter, rooty stony soil, a needle and pebble detail normal; its grass scans evened at 128 px instead of 32. About 30 s a layer on 4 cores. `build_pack.py` now leaves baked entries alone.

## Status

PR 1 in review, PR 2 open; development paused for the codebase merge. Design: three tiers (layer textures, macro and mask stamps, decal dressing), approved by Matt on 18 Dec.

## Next

- Paused (Matt, 18 Dec): pick these up after the codebase merge, from this note.
- PR 3, not started: decal dressing near the road (`ksPerPixelAT_NM`, one atlas and baked normal, placed from the stamp footprints, LOD fade at 150 to 250 m, budget rows per preset). The litter bake can make the decal atlas: lay pieces on a transparent tile and bake colour, alpha and normal the same way.
- Cliff and scree masks are in #155 (`terrain/work_masks.py` MASKS "cliff" and "scree", read with `WorkMasks.at`): drive the arid "bare" (scree) layer and the debris rings from them.
- A forest pack (`tier2_terrain_forest`): four baked forest layers (needles, moss, soil and roots, leaf and twig litter) for tracks that are mostly woodland; temperate keeps grass for meadows.
- Near and far terrain materials, road-edge sediment, understory cards following the masks (from the proposal).
- Stamps are neutral data (kind, plan points, per-kind layer weight and tint), and layers are ids with weights, so both can feed a later Godot Terrain3D export (control map plus colour map) without change.
- Findings kept: `ksMultilayer_fresnel_nm` has one shared detail normal (`txDetailNM`), so the composite normal must suit all four layers.
- AC test window: the new layers at chase distance (tile repeats, pebble scale); decals, once made, sit clean with no flicker; near and far seam invisible.
- Review follow-ups on #156: a Blender test that the baked tile wraps (edge row and column against the opposite ones); `fetch` rewrites pack.json with indent 2, which expands compact arrays (diff noise once).
- Check the dark triangular patch on the right-hand hill in the Cholla chase view.

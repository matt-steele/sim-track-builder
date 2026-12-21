# Export: pick the biome in the editor (T-289)

**Done when:** choosing Arid or Temperate in the editor gives that biome's scatter and look in the .stbg and Blender-stage exports, with Auto unchanged

**Status:** in progress (one PR): write "merged" in the slice's last PR, so no docs PR follows the merge

## What exists now

- **Picker:** Export settings > Track details > Biome (Auto, Arid, Temperate) in `godot/ui/details_panel.gd`; one pick is one undo step. The names and the notice come from `crates/stb-core/src/biome.rs`; a test keeps them equal to the scatter packs' region names.
- **Saved as** the track detail `biome` (empty is Auto, so old saves are unchanged). It goes into the intermediate's `meta.details.biome` only when picked.
- **Applied** in `blender_plus/src/stb_plus/build/choices.py` (`chosen_document`, `saved_region`): with no explicit region choice, the saved biome picks the pack, overriding tags and land cover. This is the one path the .stbg, raw AC and Blender exports share.
- **Unlisted biome** (a save naming Forest or Tropical) opens, keeps its name, exports as Auto, and the picker shows a notice.
- **Not changed:** the editor's 3D preview has no biome-driven look today (its land look is the separate Ground material picker), so the biome does not alter it.

## Follow-ups

- Make the 3D preview follow the biome (for example by default ground material) if wanted.
- Forest and Tropical entries once those packs exist: add the pack to `scatter_regions.json` and the name to `BIOME_NAMES`.

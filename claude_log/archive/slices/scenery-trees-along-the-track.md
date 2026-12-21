# Scenery: trees along the track (T-043)

**Done when:** A tree band added with two clicks beside the road scatters seeded tree cards that keep clear of road, areas and walls, follow layout edits, save with undo, show in the 3D preview, and export as `ksTree` chunks that pass stb-validate.

**Status:** merged (#287, #288, #294) on 2026-12-16; AC drive with trees is T-174.

## What exists now

- **Model and scatter** (`stb-core::scenery`): `TreeBand` (saved as `treeBands`), `TreeSpecies` (broadleaf, cypress, pine, shrub), `SpeciesMix`, a seeded `SplitMix64` (`SeededRng`, `tree_id`), the `Keepout` grid of capsules and rings, and `scatter_band`, a seeded Poisson disc scatter over the band's ribbon.
- **Editor** (`stb-core::editor`): `trees.rs` (save field, add, rules, weights, remove, reverse, drop with an element), `tree_state.rs` (undo steps, drags merged), `tree_scatter.rs` (`Editor::band_trees`, which builds the keepout from the road, kerbs, pit lane, areas and walls).
- **Editing and preview** (PR 3): the Trees tool (V) with `tree_panel.gd` (add a band with two clicks, Shift for the clicked gap, list), `tree_inspector.gd` (side, rules with core ranges, species mix, seed, New trees, remove) and `tree_view.gd` (band outlines; trees as dots and end handles while editing). `session/trees.rs` and `session/tree_edit.rs` (views, picking, edits; the scatter is memoised per document), `tree_api.rs`, and the 3D preview's `tree_layer.gd`: one `MultiMesh` per species from `terrain_session/trees.rs`, drawn with the export's tree material (`trees` part).
- **Export**: `texture::tree_atlas` (generated card atlas), `scenery::mesh` (card star per tree, merged per 200 m chunk), `scene::trees` (`ksTree` material, `trees.dds`, `TREES_<n>` visual meshes standing on the built ground). Fixtures: `trees-circuit.stbtrack` (validated in CI and `golden_trees.rs`) and tree bands on `large-circuit.stbtrack` for the export time gate.

## Follow-ups

- Show "tree limit reached" on the Trees card when the 100,000-tree track cap bites.
- Slope (35 degrees) and "beyond the built land" checks for trees.
- Sway, bent normals, alpha-preserving mips, scenery detail setting and budget warning (slice 2, T-167).
- Tree areas, brushes, moved and deleted trees, five species, user cutouts (slice 3, T-168).


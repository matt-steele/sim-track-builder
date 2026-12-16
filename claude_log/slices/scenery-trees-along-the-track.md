# Scenery: trees along the track (T-043)

**Done when:** A tree band added with two clicks beside the road scatters seeded tree cards that keep clear of road, areas and walls, follow layout edits, save with undo, show in the 3D preview, and export as `ksTree` chunks that pass stb-validate.

**Status:** in review (PR stack)

## What exists now

- **Model and scatter** (`stb-core::scenery`): `TreeBand` (saved as `treeBands`), `TreeSpecies` (broadleaf, cypress, pine, shrub), `SpeciesMix`, a seeded `SplitMix64` (`SeededRng`, `tree_id`), the `Keepout` grid of capsules and rings, and `scatter_band`, a seeded Poisson disc scatter over the band's ribbon.
- **Editor** (`stb-core::editor`): `trees.rs` (save field, add, rules, weights, remove, reverse, drop with an element), `tree_state.rs` (undo steps, drags merged), `tree_scatter.rs` (`Editor::band_trees`, which builds the keepout from the road, kerbs, pit lane, areas and walls).
- **Export**: `texture::tree_atlas` (generated card atlas), `scenery::mesh` (card star per tree, merged per 200 m chunk), `scene::trees` (`ksTree` material, `trees.dds`, `TREES_<n>` visual meshes standing on the built ground). Fixtures: `trees-circuit.stbtrack` (validated in CI and `golden_trees.rs`) and tree bands on `large-circuit.stbtrack` for the export time gate.

## Follow-ups

- Slope (35 degrees) and "beyond the built land" checks for trees.
- Sway, bent normals, alpha-preserving mips, scenery detail setting and budget warning (slice 2, T-167).
- Tree areas, brushes, moved and deleted trees, five species, user cutouts (slice 3, T-168).

## Paused (2026-12-16)

Paused at the owner's request (usage limit). PRs 1/3 and 2/3 are open and unreviewed.
PR 3 (Trees card, map drawing and 3D preview) is not started beyond `TreeRule::range`
on branch `claude/project-thread-pob47a-3`. Plan for PR 3: an engine-free
`session/trees.rs` (band outlines, handles, picking, memoised `band_trees`) and
`session/tree_edit.rs` (add between two clicks, sharing the wall click-span logic),
a `tree_api.rs` bridge, `terrain_session/trees.rs` (MultiMesh transforms per species on
the shown ground, a two-sided unit card mesh), a `trees` part in `shading_view.rs`,
and `tree_panel.gd`, `tree_inspector.gd`, `tree_view.gd` and a preview `tree_layer.gd`.
The map draws tree dots only while the Trees tool is open, to keep map edits fast.

# Scatter: temperate trees in the tree bands

**Done when:** green tracks (the temperate pack: Aurelia, and every untagged track by default) draw scanned CC0 pine, fir and broadleaf tree cards in the editor's tree bands in place of its round `TREES_` cards, as arid tracks do since #73, every output check passing on Cholla retagged coastal.

**Tickets:** T-59 (regional tree cards; the arid part was T-77). Requirements FR-8, FR-9, FR-22, NFR-5.

**Stack:** one PR.

## What changed

- `assets/packs/tier2_scatter_temperate/`: tree atlas `scatter_tree_diff.dds` (2048 x 4096 BC3), `tree_a`-`tree_d` cards (Pine Tree 01 a and c, Fir Tree 01 b, Island Tree 01), the `tree` rule and look, `editorTrees: "replace"`, licence lines.
- `scripts/assets/build_scatter_pack.py`: the top plane of a tall cell takes the cell's middle square.
- `src/stb_plus/blender/scatter_assets.py`: the card camera's scale spans the picture width.
- `src/stb_plus/build/editor_trees.py`, `build/plan.py`: `replaces_editor_trees`, false when the document has no tree bands.

The pack was baked by running the recipe chore on a copy holding only the tree recipe, so the rocks, shrubs and grass were not re-rendered (their files are byte-identical).

## Status

- Cholla r2 retagged `coastal` (preview only, with the ingest artefact): build passes every check; 501 band trees in the five bands, the 16 `TREES_` meshes hidden by flags; High budget 0.97 M drawn triangles, 668 draw calls; kn5 166 MB.
- Aurelia's fixtures have no tree bands (their AC exports have no `TREES_` meshes and no document), so on Aurelia today nothing changes until the editor gives bands.

## Next

- Per-band species mix: the editor's bands carry `mix` (broadleaf, pine, cypress, shrub); a per-model weight in the rule would honour it.
- Queue for Matt's AC window: tree card look at speed (pines' brightness, gain 1.25), density.

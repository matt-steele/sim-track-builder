# Scatter: packs picked by region

**Done when:** a track's scatter pack is picked by its region (its tags, then the land cover round its road, then a default): Aurelia (tagged coastal) gets a temperate pack of scanned CC0 mossy rocks, ferns, green bushes and meadow grass, Cholla (tagged desert) keeps the desert pack, and Cholla's green editor trees are replaced by scanned desert tree cards in the same tree bands, every output check passing.

**Tickets:** T-70 (pack by region), T-77 (arid trees in the editor's tree bands; the arid part of T-59). Requirements FR-8, FR-9, FR-22, FR-25, NFR-5.

**Stack:** each PR based on the one before.

1. The temperate pack (baked from Poly Haven scans by the existing recipe chore), a `region` in each scatter pack, the registry and the picker (`scatter/region.py`).
2. The picker in the build: `track_dressing` and `with_terrain_scatter` pick the pack, the export report names it (`scatterPack`).
3. Desert trees: a `tree` kind placed only in the document's tree bands, and the editor's `TREES_` meshes hidden (flags only) when the pack replaces them.

## Shared files

PR 2: one call each in `build/dressing.py`, `build/scatter_terrain.py`, `build/scatter_site.py`; a field in `build/export.py` (`ExportReport.scatter_pack`). PR 3: `build/export.py` (hidden names), `build/plan.py` (visual meshes), `visual/views.py` (tree colour), the desert pack.

## Status

- PR 1: temperate pack baked (21 models, 17 MB), registry with desert first and temperate as default, picker unit tested.
- PR 1 follow-up (review): one boulder had skipped decimation (26k faces); scans are now welded before decimating and a pack test holds every rock to its recipe.
- PR 2: whole suite passes; untagged test tracks now get the temperate default. The export report names the pack, region and reason (`scatterPack`).

- PR 3: Cholla r2 with terrain from this stack: every check passes; the desert pack by tags; 555 band trees (quiver trees and Searsia Burchellii cards, 60/ha) in the editor's five tree bands, the 16 `TREES_` meshes hidden by flags. Visual goldens need a refresh (no green trees, new tree kind colour).

## Next

- Temperate tree cards (rest of T-59): Poly Haven's `island_tree_*`, `tree_small_02`, `jacaranda_tree` are 2-5 M triangles, fine for rendering cards.
- A Mediterranean pack (olive, stone pine) once CC0 scans exist; coastal tracks in Portugal sit between the two.
- Queue for Matt's AC window: whether the ferns and bushes read right at speed, grass tint.

# Forest canopy: Larkspur woodland reads as dense forest with understory

**Done when:** Larkspur's tree bands place trees at the editor's band density and species mix, with an understory beneath, inside every preset's budgets

**Tickets:** T-109, T-89.

**Stack:** #100 (1/1).

## What changed

- `scatter/bands.py`: species shares and variant picks from a band's mix. Rules gain `species` (one per model) and `bandGain`; a rule with species stands in the bands only. `Site.band_mix` carries each band's density and mix (`build/editor_trees.band_mix_lookup`), also through the terrain re-place.
- Temperate pack: tree ceiling 400/ha following the bands; new `understory` kind (shrub cards, gain 4, ceiling 260/ha); preset LOD distances for `polish_scatter_understory`.
- Budgets, Larkspur export on each preset (same package, triangles do not depend on LOD): 1.25M triangles (limits 1.5M, 3M, 6M), 713 draw calls (1,000, 1,800, 3,000), all passing.

## Status

- Cholla Ridge (desert pack) built on this branch merged with main (8f573f7) and on main alone: every file of the package is byte-identical (sha256), medium preset.

- Trees follow each band's density and species mix; an understory of ferns and shrubs fills the bands (T-109, T-89). Larkspur on the low preset: 14,305 band trees and 6,755 understory plants (60/ha trees before), 1.25M of 1.5M drawn triangles, 713 of 1,000 draw calls, largest mesh 24.8k of 65.5k vertices; budget passes.
- A first build showed identical counts whatever the gain: the terrain re-place (`with_terrain_scatter`) carried the bands over but not their mix, so the rules fell back to their ceilings. Fixed and tested.
- No pictures looked at here (no renders by Matt's rule); the look is unverified until the next delivery.

## Next

- A per-preset scatter density scale (low thinner, high thicker) in the presets config.
- More CC0 broadleaf cards so broadleaf bands are not one model repeated.

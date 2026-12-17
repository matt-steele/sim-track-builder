# Forest canopy: Larkspur woodland reads as dense forest with understory

**Done when:** Larkspur's tree bands place trees at the editor's band density and species mix, with an understory beneath, inside every preset's budgets

**Tickets:** T-109, T-89.

**Stack:** not opened yet.

## What changed

## Status

- Trees follow each band's density and species mix; an understory of ferns and shrubs fills the bands (T-109, T-89). Larkspur on the low preset: 14,305 band trees and 6,755 understory plants (60/ha trees before), 1.25M of 1.5M drawn triangles, 713 of 1,000 draw calls, largest mesh 24.8k of 65.5k vertices; budget passes.
- A first build showed identical counts whatever the gain: the terrain re-place (`with_terrain_scatter`) carried the bands over but not their mix, so the rules fell back to their ceilings. Fixed and tested.
- No pictures looked at here (no renders by Matt's rule); the look is unverified until the next delivery.

## Next

- A per-preset scatter density scale (low thinner, high thicker) in the presets config.
- More CC0 broadleaf cards so broadleaf bands are not one model repeated.

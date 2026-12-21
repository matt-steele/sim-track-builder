# Terrain: overpass fix (T-129)

**Done when:** on a figure-eight that crosses itself on an 8 m bridge, the ground under and beside the bridge follows the lower road and stays at least 3 m under the deck, in the 3D preview and the AC export (ground-gaps passes), and every existing fixture exports unchanged

**Status:** merged (PRs #252, #253, #251)

## What exists now

- `stb-core::terrain::overpass`: `Overpasses::find` marks the road samples on a bridge
  deck: a stretch passing at least `OVERPASS_CLEARANCE_M` (3 m) over another stretch of
  the same road, within both half-widths plus a 2 m shoulder plus the fall from the deck
  at a 0.6 grade (capped at 60 m) of it, and more than three times that far away along
  the road (so a steep road is never a bridge over itself), and only within twice that
  reach, along the road, of a sample that actually overlaps the lower road in plan (so
  hairpin legs side by side, or a leg running on beside the road after a crossing, are
  not decks). A road that never climbs 3 m skips the search. The preview and the export
  both use it, so they agree on where the bridges are.
- Preview (`terrain::conform`): deck segments (and the segment onto each end) are left out
  of the road's own segments and of the gap fill's chords (`conform/road.rs`,
  `fill_line`), so they shape no ground. Under the deck's own segments (`Road::deck_over`,
  across each segment's length, not round its ends) the ground is left alone where it
  is at least 3 m below the deck and otherwise meets it (`conform::under_deck`), so
  there is no pit at a bridge's end and no trench beside a deck at grade.
- Export (`ground::land`): `LandSources::add_circuit` splits a circuit with decks into
  stretches on the ground (two seams and one outline hole each) and `decks`
  (`land/decks.rs`). The land runs on under a deck, shaped by the lower road and
  everything else, kept 3 m clear (hidden under the deck); ties (constraint chains that
  pull nothing) run under each deck edge and across each deck end. A tie vertex is at
  the land's height where that is at least 3 m under the deck, otherwise at the deck's
  edge (`edge_height`), so the land either meets the edge or drops away in one step of
  at least 1.5 m, which `ground-gaps` reads as another level. The grid moved to
  `land/grid.rs`.
- This also fixed a crossing bug: the even-odd road hole left the crossing square as land
  at about 4.7 m, covering the lower road under the deck.
- CI exports and validates `overpass-circuit.stbtrack` (a figure-eight, 8 m bridge), with
  and without default areas, and `overpass-hill-circuit.stbtrack` (the deck climbing past
  the crossing, a hill beside one end). Every other fixture's export is byte-identical.

## Follow-ups

- Where the ground under a deck's edge changes from meeting the deck to well clear of
  it, the land drops at least 3 m in one frame: a steep face, not a real abutment. A
  proper abutment mesh, and parapets (which would also stop cars driving off a deck's
  open sides), are 3D bridge work.
- A pit lane crossing the track is still refused at export; drivable areas, pit lanes
  and walls on or under a deck are not special-cased.
- `overpass-hill-circuit` with default areas has one 5 cm step where a gravel trap meets
  the land on the hill (also on `main`, where the same export has 14 gaps), so CI runs
  that fixture without areas; the area-to-land seam there is worth a look.
- `Overpasses::find` costs about 17 ms per preview conform on a 6 km track (release).

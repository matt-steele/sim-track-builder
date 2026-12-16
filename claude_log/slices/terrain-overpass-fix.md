# Terrain: overpass fix (T-129)

**Done when:** on a figure-eight that crosses itself on an 8 m bridge, the ground under and beside the bridge follows the lower road and stays at least 3 m under the deck, in the 3D preview and the AC export (ground-gaps passes), and every existing fixture exports unchanged

**Status:** in review

## What exists now

- `stb-core::terrain::overpass`: `Overpasses::find` marks the road samples on a bridge
  deck: a stretch passing at least `OVERPASS_CLEARANCE_M` (3 m) over another stretch of
  the same road, within both half-widths plus a 2 m shoulder plus the fall from the deck
  at a 0.6 grade (capped at 60 m) of it, and more than three times that far away along
  the road (so a steep road is never a bridge over itself). The preview and the export
  both use it, so they agree on where the bridges are.
- Preview (`terrain::conform`): deck segments (and the segment onto each end) are left out
  of the road's own segments and of the gap fill's chords (`conform/road.rs`,
  `fill_line`), so they shape no ground; nodes under a deck are kept 3 m below it
  (`Road::deck_over`).
- Export (`ground::land`): `LandSources::add_circuit` splits a circuit with decks into
  stretches on the ground (two seams and one outline hole each) and `decks`
  (`land/decks.rs`). The land runs on under a deck, shaped by the lower road and
  everything else, kept 3 m clear; ties (constraint chains that pull nothing) run under
  each deck edge at that height and across each deck end, so the land drops away at the
  deck's open edges in one step of at least 1.5 m, which `ground-gaps` reads as another
  level. The grid moved to `land/grid.rs`.
- This also fixed a crossing bug: the even-odd road hole left the crossing square as land
  at about 4.7 m, covering the lower road under the deck.
- CI exports and validates `overpass-circuit.stbtrack` (a figure-eight, 8 m bridge), with
  and without default areas. Every other fixture's export is byte-identical.

## Follow-ups

- Under the deck near each end the ground sits at the 3 m clearance while the embankment
  beside the deck is higher, so the ground under a deck's edge dips a little before the
  abutment. A proper abutment mesh (and parapets, which would also stop cars driving off
  the deck's open sides) is 3D bridge work.
- A pit lane crossing the track is still refused at export; drivable areas and walls on
  a deck are not special-cased.
- `Overpasses::find` costs about 17 ms per preview conform on a 6 km track (release).

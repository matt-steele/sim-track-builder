# Pit lane: no gap at the bridge ends (T-221)

**Done when:** A flat-ground Cholla export with no areas, and with a verge band under the deck end, passes stb-validate with no ground-gaps errors (CI fixture included)

**Status:** in review (PR #N)

## What exists now

- **The cause** (follow-up of T-212/T-213): along a bridge deck's edge the land's tie meets the deck where the ground is within `OVERPASS_CLEARANCE_M` (3 m) of it and follows the ground elsewhere (`edge_height`). Near a ramp the tie dropped 3.4 m in one 1 m piece. The steep triangles that made were read by `ground-gaps` as walls, so their neighbours' edges looked open and the probe found the steep triangle 9 cm off (3 gaps on flat Cholla with no areas; a verge band under the deck end showed it too).
- **The fix** is `ground::land::decks::soften` (`decks/soften.rs`): after the tie's heights are chosen, each piece falls away from a point that meets the deck at no more than `TIE_DROP_SLOPE` (1.5 m per m), both ways along the edge, and the first piece is `TIE_FIRST_DROP_M` (2.5 m) under the deck, so the land half way along it is already past the check's 1 m "another level". No tie height falls in the 5 cm to 1 m band the check calls a gap.
- **CI:** `cholla-flat-pit-circuit.stbtrack` (Cholla Ridge with its imported ground, terrain points, curves, relief and areas removed) is exported by `scripts/validate-exports.sh`; `tests/golden_pit_areas.rs` exports it as saved and with a verge band along the ramp (both failed before the fix with 3 gaps of 9 cm).

## Follow-ups

- The easing assumes tie pieces about a metre long (the lane's frame spacing); much shorter pieces would make the first drop steeper than 2.5 m per piece.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.

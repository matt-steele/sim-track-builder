# Braking boards: stand at the track edge

**Done when:** braking boards stand on run-off right at the track edge in front of the barrier, with every other prop still kept off run-off, and the export checks still measure each board to its corner within 0.1 m

**Tickets:** T-107, T-101.

**Stack:** one PR.

## What changed

- Boards fit on a second site (`Sites.verge`, built by `build.dressing.verge_site`): RUNOFF meshes are ground there, not keep-out. Boards use `brakingBoard.edgeGapM` (1.5 m) and no behind-the-barrier rule; every other prop keeps the main site and its rules.
- Output check: `props_problems` lets points be low over run-off only inside a placed board's footprint (`inside_boards`); `along` takes a `(distance, window)` so a board is matched near its own slot (T-101, `matchWindowM`).
- Cholla r2: all 8 boards placed, 3.5 to 5.5 m from the road edge (was 5 to 17 m), export check passes.

## Status

## Next

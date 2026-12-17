# Braking boards: stand at the track edge

**Done when:** braking boards stand on run-off right at the track edge in front of the barrier, with every other prop still kept off run-off, and the export checks still measure each board to its corner within 0.1 m

**Tickets:** T-107, T-101.

**Stack:** one PR.

## What changed

- Boards fit on a second site (`Sites.verge`, built by `build.dressing.verge_site`): RUNOFF meshes are ground there, not keep-out. Boards use `brakingBoard.edgeGapM` (1.5 m) and no behind-the-barrier rule; every other prop keeps the main site and its rules.
- Output check: `props_problems` lets points be low over run-off only inside a placed board's footprint (`inside_boards`); `along` takes a `(distance, window)` so a board is matched near its own slot (T-101, `matchWindowM`).
- Cholla r2: all 8 boards placed, 3.5 to 5.5 m from the road edge (was 5 to 17 m), export check passes.

## Status

PR #99 open, local gates green. Larkspur Downs: 6 boards, 3.5 to 6.5 m from the edge, check passes. Contact shadows of boards on run-off are skipped and counted (they use the main site, where run-off is keep-out), never draped. A board with no road within `matchWindowM` of its slot is reported (`along` returns NaN).

## Next

Follow-up (reviewer's note): tie the run-off allowance to the owning board; boards share the `polish_props` merged meshes with posts and cones, so it needs a board-only group (touches the presets stage). Placement already keeps other props 1 m clear of every board footprint, so a stray point inside one is unlikely.

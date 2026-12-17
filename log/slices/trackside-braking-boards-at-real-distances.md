# Trackside: braking boards at real distances

**Done when:** braking boards stand only before slow corners with a real braking zone, in the countdown real circuits use (300/200/100, 50 before hairpins, never a lone board), and the export's output check measures every placed board on the built road to its corner's turn-in within 2 m of its number.

**Tickets:** T-91 (PR #83), T-92 (the boards' look from reference imagery, second PR). Requirements FR-25, FR-22.

**Stack:** one PR.

**Notes:**

- Placement: `stb_plus.props.slots.board_distances` picks the set per corner from `brakingBoard` in `props/placement.json` (`maxRadiusM`, `minBoards`, `hairpinRadiusM`, `hairpinDistanceM`); `Corner.radius_m` is the element's length over its turn.
- Check: `stb_plus.props.check.board_problems` (in `PropsBuild.problems`, so every export runs it) takes each board back onto the road with `along` and measures the drive to the next corner turning `kinkDeg` or more.
- Cholla r2: 8 boards, every one measuring its number to 0.1 m. Main had 12: a lone 50 m board before Dry Lake (99 m straight), 100/50 before Windmill (radius 110 m but only 151 m of straight) and a 50 m board before Mesa Gate, which is not a hairpin. Larkspur Downs packet (17 Dec): 6 boards, all exact.
- Larkspur Downs (not a fixture yet) fails the props overhead check on 24 points of `prop_paint_black` in the structures group; the same on main, not caused here. Reported to the coordinator.
- Research: FIA Appendix O and the FIM circuit standards leave distance boards to homologation (no fixed distances or reference point); written sources describe 300/200/100/50 m boards counted from the corner. No photos could be viewed; the look is T-92.
- T-92: boards redrawn after Matt's reference photo (look only): landscape 1.8 x 0.8 m white panel box on low black feet, heavy borderless digits (`DISTANCE_STYLE` in `stb_plus.library.signs`, `distance_board` in `stb_plus.library.props_track`). Real boards stand at the track's edge in front of the barrier; ours stay behind it (props keep off run-off and stand behind the first wall): follow-up ticket T-107.

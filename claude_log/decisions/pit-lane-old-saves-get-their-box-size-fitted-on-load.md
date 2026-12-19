# Pit lane: old saves get their box size fitted on load

- **2026-12-19: On load a lane's box size is clamped into its range (0 reads as the default) and a box too long for its row spacing is shortened to spacing minus 1 m (never under 3 m); spacing and box places never move.** Alternatives: refuse such saves (they would silently lose their pit lane); raise the spacing (moves boxes). Why: reviewer found refused saves drop the lane. Reverse: remove migrate_box_size from take_pit_lane.

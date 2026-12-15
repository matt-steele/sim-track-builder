# Road profile slice decisions

Reversible choices made while building the Road profile slice of the [road profile and elevation design](../designs/road-profile-elevation.md), for Matt's review. Kept in its own file so parallel threads don't conflict in `DECISIONS.md`.

## P 1/4: core (2026-12-15)

- **Cross-sections are monotone cubics with open ends** (`Ends::Open`, new): the end points take their segment's slope, so a two-point camber is a straight line, and a crown is rounded on top (level at the centre) rather than peaked. This is what the approved mockup draws. Alternative: straight lines between points (a peaked crown).
- **25 columns across the road** (`PROFILE_COLUMNS`, one every 1/12 of the half-width, one on the centreline), straight lines between columns. The mockup used 13. Every slice is evaluated on these columns, and each column blends along the lap with the same monotone cubic as the elevation baseline.
- **Profile heights scale by the mean half-width** when the two sides differ, so the surface meets itself at the centre whatever the pivot. With equal sides (every layout today) it is exactly "height × half-width".
- **The presets are the mockup's**: flat, crowned (2% fall to each edge), camber left and camber right (4% across each side). Points must start and end exactly on the edges, sit at least 0.05 apart in `u`, and stay within ±12% of the half-width (`MAX_PROFILE_HEIGHT`, the mockup's drag limit).
- **Frames carry their cross-section** (`Frame::profile`, recentred so `position` is always on the road surface). A slice pinned at an edge moves the centre up or down by the profile's height there. `point_at`, `ground_point` and the new `normal_at` include the profile; grass beyond the edge is level with the edge, as for banking. `Frame::normal()` stays the banked plane's normal, so grid and pit markers across the road share one up direction.
- **The heading tilts with the baseline's grade only.** A profile's change along the lap moves the centre only for edge-pinned slices, by centimetres; positions stay exact either way.
- **`RoadSurface` gains `profile(s)` and `height(s, lateral, left, right)`** as default methods (flat profile), so `FlatSurface` and `ElevationBaseline` are unchanged and `ProfiledSurface` stacks a `ProfileBlend` on the baseline. The AI line, pit lane heights and terrain conform all read `height`/the frame's profile.
- **`dirty_range` reach is shared** (`surface::reach`): a profile slice edit dirties slices k−2 to k+2, exactly like an elevation point.

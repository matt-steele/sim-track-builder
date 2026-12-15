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

## P 2/4: document (2026-12-15)

- **Saved as `profileSlices`**: `[{ id, element, fraction, points: [{ u, h }], pivot }]`, the station and the shape flattened like elevation points. Ids are `v1`, `v2`, … A non-flat default profile is saved as `defaultProfile: { points, pivot }`. Both are left out when unused, so tracks without profiles save exactly as before. A field that doesn't fit the track (unknown element, fraction outside 0 to 1, a shape that doesn't build) stays an unknown field and is written back as read.
- **A new slice copies the shape of the slice before it** (wrapping round a circuit), or the default profile when there is none, so adding a slice changes nothing until it is edited ("hold a shape over a stretch" needs no extra step). Alternative: copy the blended shape at that spot, which would need 25 points to match exactly.
- **Slices are at least 1 m apart** (`MIN_SLICE_GAP_M`), like elevation points.
- **Point drags never fail**: `u` is kept between the neighbouring points (at least 0.05 apart) and `h` within ±12%; the edge points keep `u` = ±1 and cannot be removed. Adding a point puts it on the current curve, so the shape doesn't change until it is dragged. Picking a preset keeps the slice's pivot.
- **The default profile is set from a preset** (the card's "Default profile"), pinned at the centre.
- **Removing an element removes its slices in the same undo step; reversing the track mirrors every shape** (points flip across the centreline, a left-edge pivot becomes right-edge, the default profile too), so the road itself is unchanged.
- **Profile edits skip the layout rebuild** like elevation edits (`Editor::apply_surface`, now shared). One drag of one slice, or of one point of one slice, is one undo step.
- **`Editor::road_surface()` replaces `elevation_baseline()` for the preview and export**, so the 3D preview, AI line, pit lane heights and export all see the profile.

## Integration with drivable areas (2026-12-15)

- **Drivable off-track areas start from the profiled road edge**: when main gained the ground model (PRs 60, 62, 66), the merge switched `Editor::runoff_outlines` to `road_surface()` and the outline's edge height and outward slope to `RoadSurface::height` plus the profile's slope at the edge, so an area beside a crowned or cambered road meets it without a step. Without slices nothing changes.

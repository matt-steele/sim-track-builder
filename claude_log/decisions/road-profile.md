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

## P 3/4: mesh detail (2026-12-15)

- **A profiled road gets columns at most 0.75 m across** (`MAX_ROAD_COLUMN_M`; 14 strips on a 10 m road), worked out from its widest frame (`scene::road_strips`). **A road with no profile keeps the classic 4 strips**, so tracks without slices export byte for byte as before and the visual-check goldens are unchanged. Banking alone keeps the road a plane, so it needs no extra columns. The 3D preview's road strip uses the same count.
- **Normals come from the surface maths and are smooth across the road**: each column's slope is the central difference of its neighbours, blended between columns, so a rounded crown shades smoothly rather than in facets. Grass beyond the edge is level, as before.
- **Adaptive steps along the lap are deferred.** At the 2 m export step a 60 m crest (the validator's warning limit) sags 8 mm between frames (h²/8R), and profile blends change far more slowly than that. Shorter steps would mean re-lifting extra frames from the flat layout; worth doing only if AC driving shows facets. Reverse: refine in `editor::export` before `lift`.
- **The twist warning already exists** (E 3/4's `road-shape` check probes the collision meshes), so profiled tracks are covered by it.
- **CI exports a crowned and cambered circuit** (`crates/stb-validate/tests/fixtures/profiled-circuit.stbtrack`: the hilly circuit with crowned straights and corners cambered into the turn) and it must pass `stb-validate`. It passes locally with only the two known Time Attack warnings.

## Integration with drivable areas (2026-12-15)

- **Drivable off-track areas start from the profiled road edge**: when main gained the ground model (PRs 60, 62, 66), the merge switched `Editor::runoff_outlines` to `road_surface()` and the outline's edge height and outward slope to `RoadSurface::height` plus the profile's slope at the edge, so an area beside a crowned or cambered road meets it without a step. Without slices nothing changes.

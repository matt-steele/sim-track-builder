# Elevation slice decisions (T-018)

Reversible choices made while building the Elevation slice of the [road profile and elevation design](../designs/road-profile-elevation.md), for Matt's review. Kept in its own file so parallel threads don't conflict in `DECISIONS.md`.

## E 1/4: core surface (2026-12-15)

- **Positions along the lap stay plan metres.** `Frame::distance` and every anchor use the 2D map's distance, so raising a point never moves anything along the lap. `Centreline::length_3d()` gives the 3D lap length where AC needs it (`ui_track.json`, AI line). Alternative: re-measure distances in 3D after lifting, which would shift stations every time a height changes.
- **Banking is a `cross_slope` on `Frame`, with `side` kept level.** `point_at(lateral)` rises by `cross_slope × lateral`, so the footprint matches the map (approved choice 3). `Frame::normal()` gives the surface normal, and ribbons now use it (identical on a level road). Alternative: tilt `side`, which would narrow the road on the map.
- **Across the road the baseline is a straight line between the edges in metres**, not in the normalised `u`. With equal half-widths they are the same; with uneven widths the centre sits on the line, so the road stays one flat plane rather than kinking at the centreline. Reverse: `Section::height_at` in `surface.rs`.
- **Open sections arrive level at their first and last points** (end slopes zero) and hold those heights beyond them. Standard PCHIP uses a one-sided secant there, which would leave a kink where the road meets the held height. Closed laps wrap and have no ends.
- **`dirty_range` covers anchors k−2 to k+2**, the exact reach of a PCHIP knot (each slope uses one neighbour each side; each segment uses both its knots' slopes); a test checks that nothing outside it changes. With 4 or fewer anchors on a closed lap the whole lap is dirty. Callers moving a point union the ranges before and after the move.
- **Grass bands carry on the road's cross slope** past the edge for now (it is the same straight line extended). The 3D pipeline PR (E 3/4) revisits this with the terrain conform.

## E 2/4: document (2026-12-15)

- **Saved as `elevationPoints`**: `[{ id, element, fraction, leftM, rightM, linked }]`, the station flattened like the pit lane's places. Ids are `h1`, `h2`, … Left out of the file when there are none. A field that doesn't fit the track (unknown element, fraction outside 0 to 1, bad numbers) stays an unknown field and is written back as read, as the pit lane does.
- **Points are at least 1 m apart** (`MIN_POINT_GAP_M`, measured the short way round a circuit) and heights are within ±2000 m (`MAX_ELEVATION_M`). If later layout edits squeeze two points onto exactly the same spot, the second is ignored when building the surface rather than failing.
- **Height edits on a linked point set both edges, whichever knob is dragged.** On a split point, a knob sets its edge, and "both" moves the centre while keeping the banking (as the mockup's slider does). Linking levels both edges at their mean.
- **Removing an element removes its points in the same undo step** (as the design says). Reverse direction keeps each point at its spot (fraction becomes 1 − fraction) and swaps left and right.
- **Elevation edits skip the layout and racing line rebuild**, since they can't change either, so dragging a point only clones the document and records undo. A drag (same point, inside the merge window) is one undo step.
- **`pit::test_support` is `pub(crate)`** so the elevation tests reuse its stadium.

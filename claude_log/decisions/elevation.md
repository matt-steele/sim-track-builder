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

## E 3/4: 3D pipeline (2026-12-15)

- **Export lifts the layout's centreline before the start line is placed**, so heights are measured from the layout's start (the same `s` as stations) and simply ride along when the lap is restarted at the start line.
- **Grass beside a banked road is level with the nearer edge** (`Frame::ground_point`), replacing E 1/4's "carries on the cross slope". The terrain conform does the same past the edge. Why: a 10% bank would otherwise lift the outer grass 3 m.
- **Turns are measured on the map** (`Frame::heading`): straightness for the grid, the tightest turn for grass width, and the AI's corner radii all ignore climbs. Without this, a crest on a straight refused the grid and slowed the AI as if it were a bend.
- **Grid, pit and timing dummies sit flat on the road**: their up axis is the surface normal and forward is the heading kept square to it.
- **The AI line takes the road's height under each point at its offset across the road**, and its heading tilts with the climb between neighbours; AI distances stay plan metres. `ui_track.json` reports the 3D lap length.
- **Terrain conform takes banking and lets the lower road win where two roads cover a node** (a crossing), so the ground goes under a bridge, not up to its deck. The preview's terrain session switches to real road samples (`RoadSample::from_frame`) in E 4/4.
- **New `road-shape` validator check (warnings)**: grade over 20% (over 10 m runs of the fast lane), crests under a 60 m vertical radius (second difference over 15 m either side), banking twist over 1% per metre (cross slope probed on the road collision meshes 2 m either side of the line, over 5 m), and pit lane points with a road layer 1 to 4.5 m above or below (crossover clearance). Mugello passes all four, a sanity check on the thresholds. The probes read road meshes through their parents' transforms, so third-party tracks work too.
- **CI exports a hilly circuit** (`crates/stb-validate/tests/fixtures/hilly-circuit.stbtrack`: the square circuit from −3 m to 14 m with a banked stretch) and it must pass `stb-validate`.
- **Deferred to the road profile slice (P 3/4, mesh detail)**: road columns at most 0.75 m across and shorter steps at high vertical curvature. With the elevation baseline alone the road is flat across, and the 2 m export step is ample for crests of 60 m radius or more. **Deferred to E 4/4**: rebuilding only the ~100 m sectors in `dirty_range` while dragging.

## E 4/4: Godot (2026-12-15)

- **The preview draws the same lifted road the export builds**: `Editor::road_frames()` thins the layout samples to every 2 m (`PREVIEW_STEP_M`), lifts them onto the elevation surface, and the preview strip has the export's `ROAD_STRIPS` columns with surface normals. The terrain conforms to those frames, so ground meets a raised or banked road the way it will in AC.
- **Live drags redraw only the tiles whose ground changed**, found by comparing the conformed heightfield before and after (`TerrainSession::set_road` returns them), instead of mapping `dirty_range` to tiles. Why: it is exact (it also catches ground pulled by the conform's blend band), simple, and cheap at the preview's 4 m grid. The road strip itself is rebuilt whole each move (a few thousand vertices). Alternative: rebuild only the road sectors in `dirty_range`; worth it later if long tracks feel slow.
- **Point editing lives in an Elevation card in the left column**, with the selected point's heights, link toggle, grades and remove button inside the card, rather than a separate inspector card on the right. Why: the inspector already switches between element and pit cards, and the elevation controls are few. Easy to move if Matt prefers the right-hand inspector.
- **Turning on "Edit points" opens the 3D preview**, since points are edited there (the design's choice). Each point shows a knob above each edge (drags that edge's height, or both when linked) and a flat arrow on the road (slides it along). Clicks on knobs win over panning; a press elsewhere still pans.
- **New points take the road's current height**, so adding one changes nothing until it is dragged. Adding needs "Add point" pressed, then a click on the road; the click is turned into a road spot by cutting the mouse ray with a level plane at the road's height, refined four times.
- **A whole drag is one undo step** (the editor's merge keys), and only a drag that moved something reports an edit. Delete removes the selected point.
- **The long-section strip** samples the centre height at 160 places round the lap and never magnifies less than 4 m of rise, so a flat track does not look hilly.

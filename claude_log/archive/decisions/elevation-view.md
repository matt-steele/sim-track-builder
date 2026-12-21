# Elevation view decisions (T-052)

Reversible choices made while building the side-on Elevation view (VIZ-13), for Matt's review. Kept in its own file so parallel threads don't conflict in `DECISIONS.md`.

## T-052 1/3: side view data (2026-12-15)

- **Distances are plan metres from the layout's start**, the same `s` as elevation points and their stations, not 3D metres and not from the start line. Why: the side view, the map and the 3D preview then agree on where a point is, and dragging a height never shifts anything along the lap. Alternative: plot from the start line so the lap reads like a timing trace; easy to add later as an offset in the view.
- **Edge heights come from the finished road surface** (`Frame::ground_point` at each edge), so banking and road profile slices show up as the left and right lines parting, not just the elevation points' own edge heights.
- **Edits by distance reuse the editor's existing point edits** (`add_elevation_point`, `move_elevation_point`), so limits (points at least 1 m apart, heights within ±2000 m), undo merging and the document stay exactly as for the 3D knobs. A distance past the end wraps round a circuit and is clamped on an open track; a non-finite distance is refused before the editor sees it.
- **The start line shown is the export's**, chosen or automatic (`start_marks`), so it matches where the grid goes.

## T-052 2/3: the view (2026-12-15)

- **A third view in the switch above the map (Map | Elevation | 3D preview)**, rather than a bigger strip under the map or a separate window. Why: the switch already exists, the view gets the whole middle of the window, and the left and right columns stay put. The Elevation card's small long-section strip stays as a whole-lap overview.
- **Points are editable whenever the Elevation view shows**, without turning on "Edit points"; editing is what the view is for. Adding needs a double-click on the plot, or the card's "Add point" (which needs "Edit points") then a click. Turning "Edit points" on keeps the Elevation view if it is showing, and opens the 3D preview otherwise (as before).
- **A split point has three knobs**: left edge (blue), right edge (green), each drawn 9 px to its side so both can be grabbed when the heights are close, and a centre knob that moves both and keeps the banking (the card's "both" behaviour). A linked point has one knob. Sliding is a separate arrow under the plot, so a height drag can never slide the point by accident.
- **Height drags snap to 0.1 m (the card's step) and slides to 0.5 m** (the layout's sample spacing).
- **The height axis fits the whole lap (at least 4 m, plus 15% spare each side) and holds still during a drag**, refitting on release. Why: refitting while dragging makes the scale grow under the mouse and the knob run away. Only the distance axis zooms and pans; heights are always fitted.
- **Left and right edges are blue and green**, and the knobs keep the 3D preview's orange and yellow. Why: orange for the right edge clashed with the knob colour. The profile view's blue and orange mean "falls left/right", a different thing.
- **Element band clicks select the element**, like a click on the map, so the inspector and map follow. The selected element is drawn in the accent colour.
- **A hidden view reads nothing** and catches up when shown, as the 3D preview does, so editing on the map pays no cost for it.
- **Not done here**: grade labels between points on the plot (the card shows them for the selected point), vertical zoom, and snapping a slide to element boundaries. Easy follow-ups if wanted.

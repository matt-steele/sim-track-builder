# Track layout: trace a circuit from the photo (T-147)

**Done when:** Clicking along the road on the background photo and pressing Fit builds a closed layout of straights and corners (radii above 70 m allowed) that stays within a few metres of the clicks on the Laguna Seca reference.

**Status:** merged (PRs #254, #255, #256, #257)

## What exists now

- **Radius past 70 m (1/4):** a corner's radius may be typed past the slider's fast end, up
  to `MAX_CORNER_RADIUS_M` (2,000 m). It is saved as a tightness below 0: the line from the
  medium to the fast anchor carries on (`layout::defaults`). Old saves load unchanged.
- **Fitter (2/4):** `layout::fit_trace(clicks, closed, width)` returns a `TrackSpec` of
  straights and constant-radius corners plus how far the clicks are from it
  (`layout/trace/`). Clicks become a centripetal Catmull-Rom path at 1 m steps
  (`curve`); the heading is cut into runs by an exact least-squares segmentation with a
  cost per run (`segment`); a closed lap starts on its longest straight and its turns
  are evened to a whole turn (`close`); one linear least-squares solve fits the start,
  straight lengths and corner radii to the whole path (`refine`); the last small gap is
  shut by the straights. Dense clicks are averaged first; clicks longer than a layout
  may be, fits past the element limit and flat closed traces are refused early; radii
  stay within the corner limits inside the solve (`elements`). On Laguna Seca with clicks every 25 m, each up to 1 m off, it
  closes with about 70 elements, every click within 6 m and 2 m on average.
- **Editor and bridge (3/4):** `Editor::fit_trace` replaces the layout with the fit, at the
  first element's width, as one undo step (`editor/trace.rs`). Everything placed on the old
  elements goes (kerbs, areas, walls, elevation points, slices, line edits, start, pit lane,
  sector and timing lines); the photo, terrain, land blend, default profile, grid design
  and details stay. `TrackSession.fit_trace(points, closed)` returns `{error, notice}`
  (`photo_api.rs`, `session/trace.rs`).
- **Trace the road (4/4):** a section of the Background photo card (`ui/trace_panel.gd`,
  composed by `ui/photo_panel.gd`). "Trace the road" turns map clicks into points
  (`photo_view.gd` draws them, the first ringed); "Remove last point", "Clear", a
  "Closed circuit" switch (on by default) and "Fit layout", which tells what it made in
  the status toast. Tracing and two-point marking take turns; closing the card stops
  tracing but keeps the points.

## Follow-ups

- Fit turns as well as lengths and radii (a non-linear solve) so sparser clicks fit as well.
- Snap trace clicks to the road's centre on the photo (image analysis).
- Re-anchor kerbs, walls and areas to a re-traced layout instead of dropping them.

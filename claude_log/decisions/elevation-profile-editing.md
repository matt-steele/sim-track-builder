# Elevation and profile editing decisions (slice G, T-104 to T-109)

Reversible choices made while building Matt's P1 elevation and profile tickets, for review. Own file so parallel threads don't conflict in `DECISIONS.md`.

**Done when:** in the Elevation view and on the profile map, one click on bare road adds a point or slice; points and slices slide with a slider or a drag and can be deleted; profile curves copy and paste between slices; dragging up or down on the Elevation view's height labels zooms the heights; Fit view shows the whole lap and every height.

## G 1/2: Elevation view (2026-12-15)

- **A plain click on bare plot adds a point**, replacing the double-click and the card's "Add point" step in this view. A click on a knob, arrow or element band does what it did; a drag pans and adds nothing. The card's Add point still serves the 3D preview. Alternative: keep double-click; rejected because Matt asked for "as simple as clicking" (T-104).
- **Slide: arrow drag (existing) plus a "Position along the lap" slider** in the Elevation card for the selected point, in 0.5 m steps (T-105). Alternative: a numeric box only; the slider reads better for coarse moves and the arrow covers fine ones.
- **Delete: right-click a knob** in the Elevation view, beside the card's Remove point button and the Delete key (T-106).
- **Height zoom: drag up or down in the strip of height labels (up zooms in), or Ctrl + wheel, or wheel over the strip**, about the height under the pointer; limits 0.5 m to 4000 m of range (T-108). Alternative: drag anywhere on the plot; rejected because plot drags pan and add.
- **The height axis now holds still through edits** (U-10): it fits on first view of a track, grows only when the road leaves it, and a hand zoom is never overridden. **Fit view** (card button, View > Fit view, F) releases a hand zoom and fits the whole lap and every height (T-109).

## G 2/2: Road profile (2026-12-15)

- **While "Edit slices" is on, a click on the map that is not on a bar or a + button adds a slice** (T-104). A miss is silent unless the Add slice button is armed, then a toast says "Click on the road to add a slice." Why: a silent miss on a plain click avoids nagging when the user clicks the background. This replaces picking an element by clicking the road while slices are edited; turn Edit slices off to pick.
- **The click snap is 20 px past the road's edge** (U-12), converted to metres at the current zoom; it was a fixed 1 m before.
- **Slide: bar drag (existing) plus a "Position along the lap" slider** in the slice's inspector card (T-105). Slices still must stay 1 m apart.
- **Delete: right-click a bar**, beside Remove slice and the Delete key (T-106).
- **Copy curve and Paste curve in the slice card** (T-107). The copy is the whole cross-section, points and pivot, so the pasted slice draws exactly the same shape; the clipboard lives in the session (cleared on restart, not saved), and a paste is one undo step. Alternative: points only; rejected because a camber pinned at the left edge would change meaning under a centre pivot.
- **Not done**: U-12's "Apply to element with a ramp length" and the corner inspector's "Camber this corner", and U-11's numeric table. Larger designs; suggest as their own slice.

## 2026-12-16: easier editing (T-149, T-150, T-128)

- **The elevation spline is left as it is.** Heights already use a monotone cubic (PCHIP), which cannot overshoot a point's height. The Laguna report's "18% became 24%" is the peak grade of a smooth ease between level points (about 1.5 times the average), so changing the spline would move every saved elevation. Alternative: cap slopes at knots so the peak grade equals the average; it would flatten crests and change existing tracks, so it is a separate choice for Matt.
- **A new profile slice takes the default profile** (T-150), not the slice before it. Reverse: restore `shape_before` in `profile_edit.rs`.
- **T-128 extras read as "Duplicate ahead"**, the one button from the road-profile mockup still missing (copy and paste exist). The ticket text is not in the repo, so this is my reading. The copy goes 50 m ahead (a constant), and a refused place says so in the card.
- **Distance fields reuse `UnitSpin`**, so they follow metric or imperial like the other lengths.
- **Apply to element lays four slices:** a default slice one ramp before the element, the chosen shape at its start and end, and a default slice one ramp after (ramps of under 1 m are dropped). Slices already in that stretch are replaced. Why: the blend is between neighbouring slices, so this holds the shape over the element and returns to the default outside it. Alternative: keep old slices; rejected because they would fight the held shape. Ramp default is 30 m (`DEFAULT_RAMP_M`).
- **Camber this corner banks into the turn** (left turn falls left, as the road drains to the inside), using the same ramps. Reverse by picking the other preset in the same section.
- **The two lists became tables** (slice list on the map card, new point table on the Elevation card), instead of adding a second list.

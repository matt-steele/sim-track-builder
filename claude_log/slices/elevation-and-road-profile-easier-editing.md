# Elevation and road profile: easier editing (T-149, T-150, T-128)

**Done when:** On the Laguna Seca save, an elevation point or a profile slice can be placed by typing its distance, a new slice starts from the default profile, a slice can be duplicated ahead, and the existing elevation is unchanged

**Status:** in review (PRs #231, and the follow-up)

## What exists now

- **Distance fields (T-149):** the Elevation card and a slice's inspector card each have a
  number box (`UnitSpin`, shown in the chosen units) beside the position slider; typing a
  distance slides the point or slice there (`elevation_panel.gd`, `profile_inspector.gd`).
- **New slices start from the default profile (T-150):** `Document::add_profile_slice`
  no longer copies the slice before it.
- **Duplicate ahead (T-128):** a button in the slice card adds a copy of the selected slice
  50 m on (`Document::duplicate_profile_slice`, `Session::duplicate_profile_slice_ahead`),
  one undo step, with the clipboard left alone. It replaces what "copy the shape before"
  gave for holding a shape over a stretch.
- **Apply to element (T-128, U-12):** the element card has a "Road profile on this element"
  section: pick a preset and a ramp length, "Apply to element" holds it over the whole element
  and eases in and out from the default profile (`Document::apply_profile_to_element` in
  `editor/profile_apply.rs`, `ui/element_profile.gd`). Slices inside the stretch are replaced; a
  ramp is cut short where the lap leaves no room. One undo step.
- **Camber this corner:** on a corner, the same section banks it into its turn (a left turn
  falls left) with the ramp either side.
- **Numeric tables (T-128, U-11):** the Elevation card lists every point (distance, left and
  right height) and the Road profile card every slice (distance) as editable boxes
  (`ui/edit_table.gd`); a box is left alone while it has focus.
- **Laguna Seca check:** exporting the Laguna save with the branch and with its base commit
  gives byte-identical output, so nothing shifts.
- **Elevation spline unchanged:** heights already use a monotone cubic (PCHIP), so they never
  overshoot between points; no saved elevation changes. The report's 18% drop reading 24%
  is the steepest grade of an ease between level knots, not a height overshoot (see decisions).

## Follow-ups

- A gain-over-lap and grade-limit readout (U-11 mentions them); the table covers the point list only.
- A bigger Shift keyboard nudge for points: the editor has no key nudge for points today, so nothing was changed.
- Cap the steepest grade between points (the ease-in/out between level knots reaches about 1.5 times the average grade).

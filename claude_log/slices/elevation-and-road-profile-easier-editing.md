# Elevation and road profile: easier editing (T-149, T-150, T-128)

**Done when:** On the Laguna Seca save, an elevation point or a profile slice can be placed by typing its distance, a new slice starts from the default profile, a slice can be duplicated ahead, and the existing elevation is unchanged

**Status:** in review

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
- **Elevation spline unchanged:** heights already use a monotone cubic (PCHIP), so they never
  overshoot between points; no saved elevation changes. The report's 18% drop reading 24%
  is the steepest grade of an ease between level knots, not a height overshoot (see decisions).

## Follow-ups

- A bigger Shift keyboard nudge for points: the editor has no key nudge for points today, so nothing was changed.
- Cap the steepest grade between points (the ease-in/out between level knots reaches about 1.5 times the average grade).

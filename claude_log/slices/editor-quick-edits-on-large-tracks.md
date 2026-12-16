# Editor: quick edits on large tracks (T-161, T-162)

**Done when:** On the Laguna Seca save an edit or a selection shows on the map in under 50 ms (was about 430 ms) and with the 3D preview showing in under 100 ms (was about 840 ms), measured by scripts/time-edit.sh

**Status:** in progress (1/2 open: the map; 2/2 to come: the 3D preview)

## What exists now

- The findings and the ordered plan: [`perf/edit-performance.md`](../perf/edit-performance.md).
- **T-161:** the 3D preview's `runoff_editing`, `runoff_selected`, `elevation_editing`
  and `elevation_selected` setters (`godot/ui/preview3d/preview_view.gd`) return at once
  for an unchanged value, redraw only knobs (`_sync_area_knobs`), never the area ground,
  and while the preview is hidden only mark it out of date, so `rebuild` redraws it when
  it is next shown. `main.gd` sets all four on every refresh.
- **Timing:** `scripts/time-edit.sh <godot> [track.stbtrack]` runs
  `godot/tests/perf/edit_timing.gd` headless and prints three best-of-10 times: a
  selection on the map, an edit on the map, an edit with the 3D preview showing
  (`tests/perf/edit_timer.gd`, parsing in `scripts/lib/edit-timing.sh`). With no track it
  uses the 5 km fixture filled with default kerbs and areas; the CI step "Edit time
  budget (T-161)" warns over 50 ms and fails over 150 ms for the map edit.
- Laguna Seca, before and after T-161: 423 to 28 ms (selection), 420 to 28 ms (map
  edit), 822 to 426 ms (edit in the 3D preview).

## Follow-ups

- T-162 (2/2 of this slice): reuse the area ground and the terrain fit in the 3D preview
  when their inputs did not change.
- T-163: the "Later" list in the findings.

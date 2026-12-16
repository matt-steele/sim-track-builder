# Editor: quick edits on large tracks (T-161, T-162)

**Done when:** On the Laguna Seca save an edit or a selection shows on the map in under 50 ms (was about 430 ms) and with the 3D preview showing in under 100 ms (was about 840 ms), measured by scripts/time-edit.sh

**Status:** in progress (1/2 merged as PR #201; 2/2 open)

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
- **T-162:** `stb-godot::memo::Memo` is a one-entry cache keyed by its input.
  `Session::runoff_meshes` keeps the solved area ground while the areas' outlines are
  equal to last time, and `runoff_ground_stamp()` changes only when it re-solves, so
  `area_layer.gd` skips rebuilding and uploading the same meshes.
  `TerrainSession::set_road` returns at once for the road it already has, and
  `TerrainPreview.changed_tiles()` lets `preview_view.gd` (`_sync_tiles`) redraw only
  the ground tiles that changed.
- Laguna Seca, before, after T-161 and after T-162: a selection 423, 28, 28 ms; a map
  edit 420, 28, 28 ms; an edit in the 3D preview 822, 426, 54 ms.

## Follow-ups

- T-163: the "Later" list in the findings. An edit that changes the areas or the road
  still pays for the ground solve (about 185 ms on Laguna) or the terrain fit (about
  80 ms) in the 3D preview.

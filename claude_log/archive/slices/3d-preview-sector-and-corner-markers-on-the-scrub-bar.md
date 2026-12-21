# 3D preview: sector and corner markers on the scrub bar (STBG-24)

**Done when:** The driver's-eye scrub bar shows sector lines (S1, S2...) and named corner starts as ticks along the racing line, in their own colours, with a unit test for every new function (STBG-24)

**Status:** merged (this PR, one PR slice)

## What exists now

- `stb-core::camera_path` gains `MarkerKind::Sector` and `Corner` (not pit kinds).
- `editor/camera_markers.rs`: `Editor::racing_line_markers` gives the start line, each sector line
  (`S1`... in lap order; automatic thirds when the user placed none) and each named corner's start
  (`lap_sections`), placed on the line by `line_distance_at` and sorted. `racing_line_path` uses it.
- Godot: `path_ticks.gd` `colour_for` draws sectors red and corners blue (pit stays yellow); crowded
  labels already thin out. The pit routes carry no sector or corner markers.

## Follow-ups

- A supervised look in the editor window; corner markers use the element start, not the apex.

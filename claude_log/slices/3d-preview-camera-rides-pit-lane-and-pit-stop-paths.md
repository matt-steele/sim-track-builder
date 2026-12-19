# 3D preview: camera rides pit lane and pit stop paths (STBG-24)

**Done when:** In the editor's 3D preview, Drive the line runs on camera paths from stb-core::camera_path (behaviour unchanged), and a Path menu offers Racing line, Pit lane and Pit stop run, with box, entry, exit and limit markers on the scrub bar, Box jumps (B, Shift+B) and a reversed track working too; every new function has a unit test.

**Status:** in progress (PR for P1 and P2 of the design note "Preview player: camera and pit lane UX")

## What exists now

- **Core:** `stb-core::camera_path` is an engine-free route for the camera: samples of road
  surface and up every metre, markers (`StartFinish`, `PitEntry`, `PitExit`, `PitBox`,
  `SpeedLimit`), `pose(s, eye)`, `next_marker`, `stretch` and `chain`. It owns its samples, so it
  needs neither the editor nor the `.stbg` format (STBG-22): a player can build one from stored samples.
- **Editor:** `Editor::camera_path(kind)` builds the racing line (`editor/drive.rs`, one batched
  lift of the road frames), the pit lane (the pit scene's own lane frames, with boxes and the
  limiter's ends from the built `PitShape`) and the pit stop run (150 m of line before the entry,
  the lane, 150 m after the exit; `editor/camera_paths.rs`). `Editor::drive_pose` and
  `drive_length` are gone: the path replaces them.
- **Bridge:** `CameraPathView` (`camera_path_api.rs`: `load`, `length`, `closed`, `markers`,
  `pose`, `next_marker`) and `TrackSession.camera_path_kinds()`.
- **Godot:** `drive_mode.gd` rides one path (`set_path`, `next_path`, `jump_box`); keys P (next
  route), B and Shift+B (next and previous box). `drive_bar.gd` gains the Path menu and Box
  buttons; `path_ticks.gd` draws the markers over the scrub bar (pit ones yellow). Pit routes
  start at 60 km/h (`PIT_SPEED_KMH`); each route remembers its own speed. Nothing here uses a
  Godot API newer than 4.7, so the shared code is meant to run on 4.8 too (not yet run there).

## Follow-ups

- Sector lines and corner numbers as markers on the racing line (the design note lists them).
- "Look at current box" head turn on pit paths, chase and free cameras (P5).
- A supervised look in the editor window, and a golden of the pit lane view.
- P3 and P4 (the preview player) wait for the STBG sprint.

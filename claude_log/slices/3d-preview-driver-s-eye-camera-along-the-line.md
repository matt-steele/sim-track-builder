# 3D preview: driver's-eye camera along the line (T-045 T-159)

**Done when:** In the 3D preview, 'Drive the line' puts the camera at driver eye height on the racing line, following the road's elevation and camber, with play/pause, a scrub bar, forward/back keys, a speed setting and mouse look; the wheel and pinch zoom toward the cursor.

**Status:** in progress (1/1 open)

## What exists now

- **Drive the line** (button in the 3D preview's bottom-left row) puts the camera at the
  driver's eye height (0.95 m above the road) on the racing line. No vehicle is simulated.
- **Core:** `stb-core::editor::drive` (`Editor::drive_pose`, `drive_length`): blends the line
  to a distance, reads the lifted road frame at that place and offset (`point_at`,
  `normal_at`), so the eyes follow elevation, profile and banking; the heading is measured
  over 6 m of line. Bridge: `drive_pose`, `drive_length`, `drive_eye_height` in `line_api.rs`.
- **Godot:** `godot/ui/preview3d/drive_camera.gd` (state and maths), `drive_bar.gd` (play or
  pause, scrub bar, speed box in the chosen units, Exit), `drive_mode.gd` (keys and mouse),
  wired in `preview_view.gd`. Keys: Space play/pause, Up/Right forward, Down/Left back
  (Shift: 5x), `[` `]` or the wheel for speed, C looks ahead, Home to the start, Esc exits;
  drag looks around.
- **T-159:** the wheel and pinch zoom toward the ground under the cursor
  (`OrbitCamera.zoom_toward`, `plane_hit`, `OrbitControls.ground_at`).
- Checked on the Laguna Seca save: 3.6 km line, eyes 0.9 to 56 m, no jump over 1.03 m per metre.

## Follow-ups

- A supervised look in the real editor window (no display here); a golden for the driver view (CI renders goldens).
- Vehicle-height variants (eye height is a constant for now).

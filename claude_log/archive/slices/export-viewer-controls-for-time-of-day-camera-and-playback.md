# Export: viewer controls for time of day, camera and playback (STBG-23)

**Done when:** Opening a .stbg in the viewer shows a panel with a time-of-day slider that moves the sun, a Free/Driver's-eye camera selector, and play/pause, speed and scrub for the ride along the racing line

**Status:** merged (PR #568)

## What exists now

The .stbg viewer shows a top-right panel: a time-of-day slider (moves the sun through
`LightingFeature.set_time_of_day`), a Free camera / Driver's eye selector, and for the driver's eye
play/pause, speed (0.25x to 4x of 40 m/s) and a scrub bar along the racing line. Code in
`godot/addons/stbg_viewer/`: `viewer_playback.gd` (state, engine-free), `viewer_panel.gd` (widgets and
signals), `viewer_controls.gd` (wires them to the camera and package); the camera gained `aim` and
`free_look`. The lighting rig records its hour (`META_HOUR`, `hour_of`) so the slider starts at the
package's own time. Tests: `godot/tests/unit/test_viewer_{playback,panel,controls}.gd`.

## Follow-ups

- A point-to-point line wraps from the finish back to the start.
- The time slider still shows, and does nothing, when a package has no lighting rig.
- Not yet looked at in a real window (no GPU in the dev environment): check on Matt's PC.

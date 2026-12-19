# Export: .stbg viewer opens a package on Windows (STBG-23)

**Done when:** Matt runs launch_viewer.bat on Windows, picks a .stbg folder and flies around it (STBG-23)

**Status:** merged (this PR, one PR slice)

## What exists now

- `viewer/` is a small Godot 4.8 project (runtime Godot pin). Its two add-ons are links to `godot/addons/stbg_runtime` (the loader) and `godot/addons/stbg_viewer` (`viewer_app.gd` UI and loading, `viewer_camera.gd` fly camera, `viewer_input.gd` keys). Links come from `scripts/lib/viewer.sh` (Linux, CI) or junctions (Windows).
- Open a package: button (folder dialog), drop a `.stbg` folder on the window, or `-- <folder>` on the command line. Right mouse look, WASD, Q/E, Shift/Ctrl, wheel for speed.
- Windows: `C:\dev\launch_viewer.bat` (copies in the project files, `machine/dev-launchers/`) fetches the pinned 4.8 into `C:\dev\tools\godot48` and runs the viewer from the repo checkout; `launch_editor.bat` replaces `launch.bat`.
- CI: unit tests `test_viewer_*.gd`, `scripts/tests/test-viewer.sh`, and the `viewer` suite of `run-godot-tests.sh` opening a fixture.

## Follow-ups

- Camera paths and drive mode (STBG-24) are not in the viewer yet; a packaged exe (File > Export preview exe) is still open.

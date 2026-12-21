# Editor: branded boot splash

**Done when:** Launching the app shows a Sim Track Builder splash over a track photo instead of the Godot logo

**Status:** merged (PR #485)

## What exists now

The app's boot splash is `godot/assets/splash/splash.png` (1280x720), set through
`application/boot_splash/*` in `godot/project.godot`. It is cropped from the Cholla Ridge
driver's-eye view (the switchback shot), darkened with a vertical gradient, with "SIM TRACK BUILDER"
set in Inter Bold and a red rule. `godot/tests/unit/test_project_settings.gd` checks the splash is
on and its image exists.

## Follow-ups

- None.

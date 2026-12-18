# Export: kn5 through headless Blender (TP-143, TP-144)

**Done when:** File > Polished export with .kn5 writes the Blender packet, runs headless Blender on it with progress and cancel, and leaves the ground-truth .blend and the kn5 package in the chosen folder, or says why it failed

**Status:** in progress (1 PR)

## What exists now

- File > Polished export (.kn5) runs `polish_pipeline_runner.gd`: the packet stage (TP-142), then `polish_blender_runner.gd` starts headless Blender on `blender_plus/scripts/blender/build_blend.py` with `--progress`. Blender writes `<folder>/<id>.blend`, its report and the kn5 package `<folder>/<id>/` in one run.
- `polish_tools.gd` finds Blender (env `STB_BLENDER`, usual places) and `blender_plus/` (env `STB_BLENDER_PLUS`, repo root, program folder). `process_launcher.gd` wraps OS process calls.
- Progress and failures show in the status card; File > Cancel polished export stops the build. `.stbg` only is refused; `.stbg` with `.kn5` is skipped with a note (TP-145).
- Python: `stb_plus/panel/progress_file.py`, tests `blender_plus/tests/test_progress_file.py`. GDScript tests: `test_polish_*`, `test_process_launcher.gd`.

## Follow-ups

- A Preferences field for the Blender path; dialog options for preset and region.
- Not yet run end to end against a real Blender in CI (needs Matt's PC or a Blender runner).

- <Anything left open, or "None".>

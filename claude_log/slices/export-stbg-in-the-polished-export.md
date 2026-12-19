# Export: .stbg in the polished export (TP-145)

**Done when:** File > Polished export with .stbg ticked (alone or with .kn5) runs Blender with --stbg, then the headless Godot tool, and leaves <id>.stbg in the chosen folder, with progress, cancel and a clear failure reason

**Status:** merged (PR to be numbered at merge)

## What exists now

- Ticking .stbg in File > Polished export (alone or with .kn5) adds `--stbg` to the headless Blender build (`polish_blender_runner.gd`), which writes `<id>.stbg-handoff/` beside the kn5 package. `polish_stbg_runner.gd` then runs the editor program headless on `res://tools/stbg_tool.gd` (STBG-22) and leaves `<folder>/<id>.stbg`, following its progress file like the Blender stage. `polish_pipeline_runner.gd` chains the stages: the last 10% of the bar is the packing, and Cancel stops whichever runs.
- `polish_tools.gd` finds the program (`STB_GODOT` or the running editor) and the project folder.
- Tests: `test_polish_stbg_runner.gd`, plus additions to the pipeline, blender runner and tools tests.

## Follow-ups

- A built (exported) editor may not carry `res://tools/`; needs checking when the app bundle is made.
- Not run end to end against real Blender in CI (needs Matt's PC): ask him to tick .stbg once.
- The preview exe (STBG-23) box is still disabled.

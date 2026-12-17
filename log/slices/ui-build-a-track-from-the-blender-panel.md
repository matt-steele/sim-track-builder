# UI: build a track from the Blender panel

**Done when:** Matt opens an editor export in Blender's Track Polish panel, picks region, band scheme, preset and stages, presses Build and watches the scene fill stage by stage, then Export to AC writes the same package as the command line with the same choices

**Tickets:** T-103, T-104, T-105, T-106.

**Stack:** not opened yet.

## What changed

- `build/choices.py`: `BuildChoices` (region, bands, preset, stages left out), `choice_lists()` from the core's registries, `chosen_document` (tags rewritten on a copy), `without_stages`, and `planned`, which every build now plans through. `ExportOptions.preset` became `ExportOptions.choices`.
- `cli_choices.py`: `--region`, `--bands`, `--preset`, `--skip` for `stb-plus export` and `scripts/blender/build.sh`, and the inverse (`choice_arguments`) for the panel's command line.
- `panel/` (no `bpy`): `StepRunner` (steps one at a time, skipped stages, failure kept with its step), the inputs found from a picked document, report lines.
- `blender/steps.py`: the Blender build as 13 named steps; `run` loops over them. `pipeline.py` keeps the scene creation and the check.
- `blender/addon.py`, `ui_props.py`, `ui_run.py`, `ui_panel.py`: the Track Polish panel. `scripts/blender/ui.sh`, `ui.bat`, `track_polish.py` open Blender with it; `addon_smoke.py` is CI's smoke test.

## Status

- Headless Cholla build through the steps: AC package byte-identical to main's `build.sh` (all files).
- Panel build of Cholla in a real Blender window (Xvfb, llvmpipe), defaults: AC package byte-identical to `build.sh`, three takes, the last with read, plan and export on a worker thread. Report identical apart from the seconds.
- Screenshots of the workflow: `/mnt/project-files/ui-build-a-track-from-the-blender-panel/`.

## Next

- After merge: Matt's launcher `.bat` on his PC starts `scripts\blender\ui.bat` (T-106, only with his go-ahead).
- Follow-ups: a Render previews button (the `preview.sh` views from the panel); copying the package into AC's `content/tracks/` from the panel; per-stage rebuild without re-planning (FR-20 caching).

# Export: Blender status strip and one-click download (TP-141, TP-144)

**Done when:** With no Blender the Export dialog shows a Download button before any run (asking first), a wrong Blender series is refused before starting, and Preferences > Export shows the same status

**Status:** merged (this PR): phase 2 of the export UX proposal; phases 3 and 4 follow

## What exists now

The Export dialog (`godot/ui/shell/export_dialog.gd`) shows a Blender status strip (`blender_strip.gd`) for any request that needs Blender, drawn from one read-only `BlenderStatus` (`blender_status.gd`) that `blender_status_reader.gd` makes with the same finder the run uses (`polish_tools.gd`). States: ready (version and source), not installed (Download button with the pinned version and size), wrong series (found version; "Install ... beside it", or advice to repoint `STB_BLENDER`), downloading (bar and Cancel), unavailable (why). Export stays off, and "Quick AC export instead" appears, until Blender is ready; File > Export again opens the dialog instead of starting when Blender is not ready. Preferences > Export shows the same strip. The download is asked for, never automatic; the strip and the run share the pipeline's installer. Choices in `claude_log/decisions/export-blender-status-strip-and-one-click-download.md`.

## Follow-ups

- Phases 3 (progress view with console) and 4 (preview exe).
- Preferences > Export has only the Blender status so far; default folder, default preset and the verbose default come with phase 3.
- The polished pipeline still downloads Blender itself if started without the dialog's check (not reachable from the editor now); remove that branch when convenient.
- The `blender --version` look blocks the main thread for about a second the first time it meets a system or `STB_BLENDER` Blender; move it to a worker if it is noticed.
- Not tried against a real download or a real wrong-series Blender on Matt's machines.

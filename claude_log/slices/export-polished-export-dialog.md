# Export: polished export dialog (TP-141)

**Done when:** File > Export > Polished export... lets the user pick .kn5, .stbg or both and an output folder, shows a disabled preview exe placeholder (STBG-23), and keeps the quick AC export as the fallback

**Status:** in review (one PR)

## What exists now

- File > Polished export... opens `godot/ui/shell/polish_export_dialog.gd`: tick .kn5, .stbg or both, pick a folder, a disabled "preview exe" box (placeholder for STBG-23), and a "Quick AC export instead" button (the existing quick export, the fallback, TP-146).
- `polish_request.gd` is the plain value the dialog fills in. `polish_runner.gd` is the interface and stand-in runner: it reports "not built yet", so confirming shows that reason in the status card. `main.gd` (`show_polished_export`, `on_polish_requested`) wires them.
- Tests: `test_polish_request.gd`, `test_polish_export_dialog.gd`, `test_main.gd`.

## Order for the rest (proposed)

1. TP-142: common stage, the editor writes the Blender packet into the chosen folder (reuse `start_blender_export`).
2. TP-143: run headless Blender on the packet, write the ground-truth .blend and report.
3. TP-144: after Blender, run the headless kn5 package for .kn5.
4. TP-145 (with STBG-22): run the Godot plus tool for .stbg.
5. TP-146: Blender missing or stage fails: offer the quick export; progress and failure reporting.
Each step replaces `polish_runner.gd` behaviour behind its `unavailable_reason` and `run`, so the dialog does not change. Preview exe (STBG-23) enables the dialog's placeholder box.

## Follow-ups

- Remember the last formats and folder in preferences (kept out to stay small).

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.

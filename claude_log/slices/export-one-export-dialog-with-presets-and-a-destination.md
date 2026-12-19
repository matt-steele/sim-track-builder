# Export: one export dialog with presets and a destination (TP-141)

**Done when:** Every current export path is reachable from one dialog (Ctrl+E), the Export card no longer holds a folder field, and Ctrl+Shift+E repeats the last preset.

**Status:** merged (PR pending): phase 1 of the export UX proposal; phases 2 to 4 follow in later slices

## What exists now

File > Export... (Ctrl+E) opens `godot/ui/shell/export_dialog.gd`: a preset chooser (`export_presets.gd`: Quick AC, AC polished, Formula Libre, Everything, Blender packet, Custom), the output ticks, and the destination (track id, folder, live re-export) which the dialog adopts from `ExportPanel.destination`. `main.gd` runs the confirmed request (`run_request`: quick presets go through the export module, others through the polish runner) and remembers the preset (`export_preset`, `export_formats` preferences). File > Export again (Ctrl+Shift+E) repeats it without the dialog. The menu is Export..., Export again, Export console, Cancel export, Track details. Phases 2 to 4 (Blender status strip, progress view, preview exe) are not built.

## Follow-ups

- Phases 2 to 4 of the proposal. The failure reason and Copy details still sit in Track details until phase 3 puts them in the progress view.

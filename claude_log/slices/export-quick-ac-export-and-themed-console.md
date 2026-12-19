# Export: quick AC export and themed console (TP-146, TP-152)

**Done when:** File > Quick AC export (no Blender) writes the AC folder directly and a failed polished export points to it, and the Export console looks like the app's other dialogs

**Status:** merged (one PR; see the PR for its number)

## What exists now

- File > Quick AC export (no Blender) (`main.quick_export`, entry in `editor_commands.gd`) writes the AC folder directly. It does not change the preset File > Export again repeats. The Export dialog's "Quick AC export instead" button (blender missing) already existed.
- A failed polished export adds a line to the console pointing at that menu entry.
- The Export console (`polish_console.gd`) is now an AcceptDialog with the app's dialog look (`GLOBAL_DIALOG_VARIATION`), a caption, a monospace log, a primary Copy button and the app spacing. It is not modal, so File > Cancel export works while it is open.

## Follow-ups

- None.

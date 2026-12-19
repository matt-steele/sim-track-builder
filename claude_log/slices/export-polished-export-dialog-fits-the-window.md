# Export: polished export dialog fits the window (TP-141)

**Done when:** The Polished export dialog is only as tall as its content and keeps Export and Cancel inside the window

**Status:** merged (PR just opened with this note)

## What exists now

- `polish_export_dialog.gd`: the hint and note labels wrap at a fixed width (`TEXT_WIDTH`) and the dialog resets to its content size and opens clamped to 90% of the window. Same cause as the photo rights dialog (#454): wrapped labels with no width made the dialog very tall.

## Follow-ups


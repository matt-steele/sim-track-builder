# Export: corner names and an editable export (T-041)

**Done when:** On Laguna Seca, name a corner in the editor, export, and the folder holds a sections.ini with that name plus the .stbtrack that reopens as the same track

**Status:** in progress (PR 1 of 3: corner names in the model and the export)

## What exists now

- **Corner names (T-041):** an element can carry a name (`Document::set_corner_name`,
  `editor/corner_names.rs`), saved as `cornerNames` (element id to name) and kept through
  reversal, splits and removal. An undoable `Editor::set_corner_name` merges typing into one step.
- **sections.ini:** `Editor::lap_sections` turns the named elements into shares of the exported
  lap; `acdata::sections_ini` writes `data/sections.ini` (`IN`, `OUT`, `TEXT`, CRLF, a part over
  the start line split in two). No named element, no file.

## Follow-ups

- <Anything left open, or "None".>

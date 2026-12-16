# Export: corner names and an editable export (T-041)

**Done when:** On Laguna Seca, name a corner in the editor, export, and the folder holds a sections.ini with that name plus the .stbtrack that reopens as the same track

**Status:** in review (PRs #240, #241 and 3/3)

## What exists now

- **Corner names (T-041):** an element can carry a name (`Document::set_corner_name`,
  `editor/corner_names.rs`), saved as `cornerNames` (element id to name) and kept through
  reversal, splits and removal. An undoable `Editor::set_corner_name` merges typing into one step.
- **sections.ini:** `Editor::lap_sections` turns the named elements into shares of the exported
  lap; `acdata::sections_ini` writes `data/sections.ini` (`IN`, `OUT`, `TEXT`, CRLF, a part over
  the start line split in two). No named element, no file.
- **Naming in the editor:** the element card has a "Corner name" box for corners
  (`godot/ui/corner_name.gd`; bridge `corner_names_api.rs`, `session/corner_names.rs`); the
  Elements list leads a named element with its name. Neighbouring elements with one name
  (a hairpin built from two corners) become one section.
- **Editable export:** the app's export writes the track's own save as `<id>.stbtrack` in the
  folder (`BuiltTrack::embed_source`); open that file with File > Open to edit the track again.
  The `stb-export` CLI does not embed it.
- **Laguna check:** a copy of the Laguna Seca save with corners named (Andretti Hairpin, Corkscrew,
  Turn Eleven) is in the project files, `corner-names/`; its export has 3 sections in `data/sections.ini`.

## Follow-ups

- A supervised AC drive to see the names on the timing screen.
- The Open dialog could take an export folder directly instead of its `.stbtrack` file.

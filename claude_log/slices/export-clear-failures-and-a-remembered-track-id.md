# Export: clear failures and a remembered track id (T-145,T-152)

**Done when:** A failed export says which step failed, and where on the track when known, with a Copy details button; a re-opened track exports to the same id and folder as before.

**Status:** in review (2 PRs, stacked)

## What exists now

- A failed export says which step failed (building or writing) and the core's own reason, which names the area or wall at fault. The Export card shows it under the status line with a "Copy details" button (`godot/ui/export_panel.gd`). A panic in the export thread is caught and reports its message (`stb-godot/src/worker.rs`).
- The track id and export folder are saved with the track (`exportId`, `exportFolder` in `trackDetails`; `stb-core::details`, `editor/details.rs`). Exporting remembers them; opening a track puts them back in the Export card, or suggests an id from the track's name when none is saved. Remembering is not an undo step and does not mark the track unsaved.
- Choices: [`decisions/export-failures.md`](../decisions/export-failures.md).

## Follow-ups

- Failures still carry no map position beyond the item's name (a click-to-select link from the message to the area or wall is not built).
- A supervised check on Matt's PC that a reopened Laguna track exports to its folder.

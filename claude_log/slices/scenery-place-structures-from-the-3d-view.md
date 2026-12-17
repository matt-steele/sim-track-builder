# Scenery: place structures from the 3D view (T-251)

**Done when:** A structure can be placed and moved by clicking in the 3D preview

**Status:** merged (PR #435)

## What exists now

With the Structures card's "Edit structures" on, the 3D preview picks, drags and places
structures (the map still does too; both go through the card, so every change is undoable and
nothing new is saved).

- `ui/preview3d/structure_picker.gd`: engine-free ray against each structure's turned box (its
  four map corners extruded from the sunk foot to the top). A click on a wall or roof picks it,
  not the ground behind it.
- `ui/preview3d/structure_tool.gd`: press grabs a structure (selecting it), the drag slides it
  over the ground keeping the grab offset, a click on bare ground adds one while adding. It
  emits `picked`, `moved` and `tapped`; `preview_view.gd` forwards them as `structure_*` signals
  and `main.gd` connects them to the same card handlers as the map.
- `PreviewView.set_structure_editing(editing, adding)` is set from `sync_structure_view`.

## Follow-ups

- No selection highlight on the 3D box yet (the map shows it, and the inspector opens).
- `StructurePicker.FOOT_SINK_M` copies `STRUCTURE_SINK_M` (0.3 m): expose it from the extension (NFR-18) so they cannot drift. The picker also takes the foot from the ground at the centre, the export from the lowest corner (harmless for picking).
- Structures on the pit bridge or road: done in `scenery-structures-on-bridges-and-the-pit-road.md` (T-253).

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.

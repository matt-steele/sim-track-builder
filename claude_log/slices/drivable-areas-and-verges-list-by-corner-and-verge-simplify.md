# Drivable areas and verges: list by corner and verge simplify (T-151, T-130)

**Done when:** the Drivable areas list groups Laguna Seca's 63 areas under a heading per corner (or by layer), a map click and a list click select the same area, and Simplify drops a verge band's unneeded points without moving its edge

**Status:** merged (PR #237)

## What exists now

- Simplify (T-130): `Document::simplify_runoff` (`editor/runoff_simplify.rs`) tries dropping each boundary point and keeps a drop when the area still builds and its boundary stays within `SIMPLIFY_TOLERANCE_M` (0.1 m) of the original (`ground::max_deviation_m`). Points with a height offset, and their neighbours, are kept; at least 2 points stay. One undo step, none when nothing goes. Godot: `TrackSession.simplify_runoff_area` -> `{removed, error}`; a Simplify button in the Drivable areas card.
- List (T-151): every area view carries `corner` (1-based in lap order, `ground::corner_number`, nearest corner to the area's middle) and `along_m`. `ui/runoff_rows.gd` orders the list: by corner (default, a muted "Turn N" heading per group, areas along the lap) or by layer (the stack, top first). Selecting on the map already highlights and scrolls the list row; clicking a row selects the area on the map. Nothing in the save changed.

## Follow-ups

- Area names are still "Gravel trap 12"; the corner heading carries the corner. Renaming at default placement was left out so saved names never change under the user.

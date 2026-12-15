# Walls, barriers and fences decisions

Reversible choices for the walls slice (T-022, SURF-3), for Matt's review. Kept in its own file so parallel threads don't conflict.

Done when: walls (concrete, tyre wall, Armco, catch fence) can be placed by stretch and side with a gap from the road and a height, save in `.stbtrack` with undo, export as visible meshes that are also `WALL` collision meshes and pass `stb-validate` in CI, and are edited from a Walls card on the map.

## Walls 1/3: the wall model, saving and edits (2026-12-15)

- **A wall is anchored like an off-track area:** a start and an end `Station` (element id and fraction), a side, a gap from the road edge (`offsetM`) and a height (`heightM`), saved as `walls: [{ id, kind, side, start, end, offsetM, heightM }]`. Editing other elements never moves it; removing an element drops walls with an end on it (undo brings them back); reversing the track keeps each wall where it is on the ground. Alternative: absolute world polylines, which would not follow layout edits.
- **Four kinds with fixed thickness and a default height:** concrete wall 1.0 m high and 0.6 m thick, tyre wall 0.9 m and 0.8 m, Armco 0.75 m and 0.3 m, catch fence 4.0 m and 0.1 m. Thickness is not edited (one less control; real barriers come in standard sizes). Changing a wall's kind resets its height to the new kind's default. Named in `wall/spec.rs`.
- **New walls stand 3 m from the road edge** (room for a kerb and a strip of verge). Gap 0 to 200 m, height 0.3 to 10 m, at most 128 walls, at least 1 m long.
- **On a circuit a wall may run over the start line** (an end at or before its start wraps round the lap); on an open track that is refused as backwards.
- **A wall whose far face would reach 95% of the way to an inside turn's centre is refused**, so it never folds back on itself. An edit that would break a wall that fits is refused, so a drag stops at the last good place; a wall that no longer fits after a layout edit takes any good value, so it can be mended (the same rule as the areas).
- **Undo:** add, kind, side and remove are one step each; a drag of one wall's end, height or gap merges into one step. Wall edits skip the layout rebuild, as terrain edits do.
- **A file whose walls fail the checks keeps them as an unknown field**, so saving writes them back as read.

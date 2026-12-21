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

## Walls 2/3: walls in the export (2026-12-15)

- **Each wall mesh is drawn and is also the collision mesh**, named `<wall number>WALL<mesh number>` (`01WALL1`). AC treats any physical mesh with `WALL` in its name as a wall, and `WALL` is one of its built-in surfaces, so no `surfaces.ini` section is written. `stb-validate` warns about that (as it does for any built-in key), because Formula Libre may not define it; to confirm with Formula Libre. Alternative: a hidden collision box plus a separate visual mesh (`0`-numbered), as some Kunos tracks do; one mesh is half the data and the collision then matches what you see.
- **A wall is a box:** the road-facing face, the top, the far face and two end caps, each face with its own vertices so the edges stay sharp. Cross-sections every 1 m along the stretch (`WALL_STEP_M`), meshes cut under the usual vertex limit. Walls cast shadows; the ground does not.
- **Walls stand on the ground actually built.** Each cross-section's two feet are probed on the export's collision ground (road, areas, land), the layer nearest the road edge's height; the foot sinks 0.3 m below the lower side and the top is the wall's height above the higher side, so no gap shows on slopes. Walls are built after the spawns are stood, and the ground probe, `ground-gaps` and spawn checks now skip any mesh with `WALL` in its name (AC's rule), so a wall's flat top is never taken for ground.
- **Procedural textures, one per kind used**, 256 px for 2 m of wall (`texture/barrier.rs`): noisy light-grey concrete, rows of black tyres, Armco (a ridged steel rail on top and a post per 2 m, clear between) and catch fence (diamond wire, a post and a top rail, clear between). Armco and catch fence materials are alpha-tested (`ksAlphaRef` 0.5), so you see through them while the collision box stays solid. Walls do not use the export's texture size setting or cache: four small textures cost a few milliseconds.
- **New CI fixture `walls-circuit.stbtrack`**: the terrain circuit with a tyre wall 45 m out behind the gravel trap, concrete over the hills inside two corners, Armco over the start line and a 4 m catch fence. `scripts/validate-exports.sh` exports and validates it, and the golden test `walls_of_every_kind_export_and_validate` does the same in `cargo test`.

## Walls 3/3: editing in the app (2026-12-15)

- **A Walls card on the left and a wall card in the inspector**, like the Land terrain pair: Edit walls, a kind chooser, Add wall, and a list (number, kind, side, length, or "does not fit"); the inspector has kind, side, height, gap from road, length, why it does not fit, and Remove. Delete removes the selected wall. Ranges come from the core (NFR-18).
- **A wall is added with two clicks beside the road**: the first sets the start, the side (whichever side of the centreline it is on) and the gap (how far beyond that edge it is; a click on the road gives the default 3 m); the second sets the end. On a circuit the shorter way round is taken, so the clicks may come in either order; two clicks under 1 m apart are refused (otherwise a circuit would get a whole lap of wall). Alternative: drag out a wall in one gesture; two clicks match how areas and terrain points are added.
- **Walls are always drawn on the map**, as a thick line along the road-facing face, as wide as the wall (at least 2 px) and coloured by kind (light grey concrete, black tyres, steel-blue Armco, pale yellow fence). Handles at both ends show only while editing; dragging one slides that end along the road. A press on a wall selects it. Alternative: show walls only while editing; walls change how the track drives, so they stay visible.
- **The 3D preview did not draw walls at first.** Added in the next section.

## Walls in the 3D preview (2026-12-15)

Done when: the 3D preview draws every wall that fits the layout, as the export builds it (same meshes and wall materials), standing on the ground the preview shows, and the `ui_preview_walls` golden shows it.

- **The preview reuses the export's wall meshes** (`wall_meshes`) from `Editor::wall_builds` (the walls that fit, at road edge height; the export shares the same `wall_build`). A wall that no longer fits is left out, as kerbs are.
- **Walls stand on the preview's ground** (the natural ground fitted to the road), not the export's collision probe, so they can differ by centimetres from the export on steep land. Alternative: build the full collision ground for the preview; too slow for live edits.
- **One material per wall kind** through preview parts `wall_concrete`, `wall_tyrewall`, `wall_armco`, `wall_catchfence` (`TrackShaders.part_shading`); Armco and fence use the cut-out shader like the export's alpha-tested materials.
- **Golden `ui_preview_walls.png` was made on a Linux software-GL machine, not CI.** If CI's picture differs beyond tolerance, refresh it with `scripts/visual-check.sh ... --update` from the CI artifact. Existing goldens were left untouched.

## Walls and barriers: snapping and boundary wall (2026-12-16)

Done when: a wall end follows only the road it started on, walls stand clear of kerbs, and every export has a wall round the edge of the land.

- **A dragged end searches only 300 m either side of where it is** (T-153), rather than the whole lap, so passing near an infield road or the other leg of a hairpin never snaps it across; a fast pointer catches up over the next moves. A new wall's second click is held to 1,500 m of the first, the same idea. Alternatives: lock to the element the end started on (a wall crossing several elements would not drag along them); show the followed road on the map (not built yet).
- **A wall's gap is at least the kerb's width** (T-176): the wall steps out where a kerb is wider than its gap and returns after it. The saved gap is untouched. Alternative: refuse such walls (too fussy for a drag).
- **The boundary wall is automatic and always on** (T-091): four 6 m concrete walls, one per side of the land's bounding box, standing inside the box by a land spacing plus the wall's thickness so they stay on built ground. Alternatives: follow the land's actual outline (more meshes for no gain on a rectangular land); a per-track switch (needs a saved setting and UI; left as a follow-up). Reverse: drop the `boundary_walls` call in `editor/land_export.rs`.

## Walls and barriers: boundary wall hidden by a falling edge (2026-12-16)

Done when: every export's land runs 60 m past the boundary wall and falls at least the wall's height by its edge, and the wall is collision-only, so the player never sees it.

- **The land's edge is a standard 60 m skirt that sinks 8 m** (T-217): past the playable box (the seams' box plus the 100 m margin, where the wall stands) the grid carries on for 60 m and its points sink by a smooth step to 8 m, the wall's 6 m plus 2 m. Built into the one land triangulation as a height term, so there is no extra seam and the skirt costs only the extra grid points. Alternatives: a separate skirt mesh (needs its own seam with the land's irregular edge); a vertical cliff (a visible hard edge, and wall-height steps break the `ground-gaps` check). Reverse: set `LAND_SKIRT_M` to 0.
- **The boundary wall is not drawn, only solid** (T-217): "never visible" cannot hold for a 6 m slab standing on the ground a player drives towards, however the land falls beyond it, so its meshes are written with the kn5 `visible` flag off and keep the `WALL` name. The 3D preview does not draw it. Alternative: keep it drawn and rely on the skirt alone (the wall stays plainly visible); to be confirmed in Formula Libre that an invisible `WALL` mesh still collides.

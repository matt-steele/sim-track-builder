# Pit lane: bridge and tunnel crossings (T-220 T-189 T-192 T-080)

**Done when:** A pit road that crosses the track can be a bridge or a tunnel with customisable geometry, collides in AC and Formula Libre, and shows in the 3D preview

**Status:** in progress (bridge options 1/N open)

## What exists now

- **Bridge options (T-220, absorbs T-189 and the bridge half of T-080):** each pit merge
  saves a `bridge` (`pit::Bridge`: deck thickness, parapet height, abutment thickness,
  pier spacing and width; zero leaves a part out; default is slab, parapets, abutments).
  `pit::structure` builds beams (rectangular cross-sections along the lane) from the built
  lane: slab and parapets over the raised stretch, abutments at each deck end, piers where
  the lane is 2.5 m or more up and clear of the main road. `PitScene::structure` carries them.
- **Export:** `scene::structure::add_structure` writes parapets, abutments and piers as
  `NNWALLn` collision meshes (concrete wall material) and the slab as visual-only `BRIDGEn`.
- **Preview:** `TerrainSession::wall_arrays` appends the beams as concrete walls, so the
  existing wall drawing shows them. Inspector rows: `editor/pit_fields/bridge.rs`.

## Follow-ups

- Tunnel (T-192), main road crossing itself, a supervised AC drive over the bridge.

## Checkpoint (2026-12-16, for the continuation thread)

PR 1/3 (#359, bridge options for pit crossings) is open. Remaining, in order:

**2/3, the racetrack crossing itself (Matt's request).** `terrain::Overpasses::find`
already marks deck samples on the main road. Plan: (a) have `Pass` record `below_m` (height
over the lower road) and the plan gap to its edge, and keep per sample `under_m` and `gap_m`
in `Overpasses`; (b) a `road_bridge_beams(road, overpasses, bridge)` that builds a
`StructureLane` (raises = `under_m`, decks = `is_clear`, `clear_of_road_m` = `gap_m`) and one
`Crossing` per deck run (`pit::bridge_beams` already takes any lane; ignore the `PitEnd`);
(c) a track-level `roadBridge` (`pit::Bridge`) saved like `edge_lines` (`editor/edge_lines.rs`
is the pattern: document field, `scenario_extras` key, undoable setter, bridge API, Track card
row built from a field table), carried to `SceneSpec` and the preview's `wall_arrays`;
(d) `editor/land_export.rs::add_road` still refuses an open road that passes over itself
(`NO_OVERPASS`); circuits already export. Test on a circuit that crosses itself (the
`overpass` golden in `stb-validate`).

**3/3, tunnel (T-192, tunnel half of T-080).** Design notes: a tunnel is the lane going
under the main road. Add `CrossingKind {Bridge, Tunnel}` per merge; for a tunnel `lane/ramp.rs`
lowers the lane (negative raise) by depth with 10% ramps; the stretch under the road and its
shoulder is left out of the land's rings (the road above is the roof; add a roof slab beam
under it), the open cut either side is a trench with retaining walls (beams, `WALL`
collision) ending in portal walls at the road edge. Hard part: the land (`ground::land`,
`sources/open.rs`, `decks.rs`) must hold the lowered lane as an open stretch at its own
height and ignore the covered stretch; the pit lane must not overlap the main road's ring in
the Delaunay constraint set. Needs Opus 5.5 (mesh and terrain geometry).

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.

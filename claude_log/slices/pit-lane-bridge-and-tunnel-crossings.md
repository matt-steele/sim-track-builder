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

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.

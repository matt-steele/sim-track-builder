# Scenery: structures on bridges and the pit road (T-253)

**Done when:** A structure can stand on a bridge deck or the pit road at the right height, in the 3D preview and the AC export

**Status:** in progress (3 PRs in review)

## What exists now

A structure has a saved `onRoad` switch (`Structure::on_road`, default off, a missing field
reads as off). `Structure::base_height` takes every surface under a spot, lowest first: off
stands on the lowest, on stands on the highest at each of the centre and corners (a bridge
deck over the road, the raised pit road) and the lowest of those, less the 0.3 m sink.

- **Export:** `scene::placed` feeds it `SurfaceProbe::heights_at`, so the structure's meshes
  stand on the deck. No schema change: the kn5-frame position already holds the height.
- **Preview:** `scenery::road_heights` reads the road layers over a spot from frames (centre
  height plus banking, within the road's width). `TerrainSession::layers_at`
  (`terrain_session/walls.rs`) adds those of the main road and the pit lane to the shown ground.
- **Editor:** `Document::set_structure_on_road` (undoable), `TrackSession.set_structure_on_road`,
  the view's `onRoad`, and the inspector's "Stands on the road or bridge deck" box.

## Follow-ups

- A supervised AC drive over a structure on a deck. The preview reads frames, the export the mesh, so they can differ by centimetres.
- Placing by click does not switch it on by itself; the box is in the inspector.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.

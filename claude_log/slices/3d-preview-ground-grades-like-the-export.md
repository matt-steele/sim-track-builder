# 3D preview: ground grades like the export (T-182)

**Done when:** on a track with a pit lane or drivable areas beside the road, the 3D preview's ground between them and the road grades evenly as the export's land does, with no dip the export lacks

**Status:** in progress (T-182 only)

## What exists now

- The preview's ground fit (`terrain::conform_to_roads`; `conform_to_road` is the one-chain
  case) meets several chains at once and the gap fill grades between all of them, as the
  export's land does. Nothing is saved: it follows the document.
- Besides the main road the preview now feeds it the pit lane's stretches on the ground
  (`terrain_session/others.rs::pit_chains`, split at bridge decks) and the drivable
  areas' outer edges (`seam_chains`: zero-width samples at their own heights; `join_seams` first chains the export's two-vertex edges end to end, since a chain of its own costs the fit a whole road index each), gathered by
  `Session::preview_other_roads` (`session/preview_roads.rs`) the way the export's
  `LandSources::add_areas_beside` does, from the kept per-cluster area ground (no new
  solve). `TerrainSession::set_other_roads` only marks them stale; the `set_road` that follows refits once for both.

## Follow-ups

- Terrain curves' seams and kerbs' outer edge are still not separate chains in the
  preview (kerbs lie inside the road's own shoulder, so the road's edge stands in).
- The preview's area edges come from the areas' own ground, not the ground cut round the
  pit lane as in the export; edges along the lane are skipped, so the two agree except in
  a few metres where an area is cut by the lane's flare.
- Not measured yet: the fit's cost on Laguna Seca with a pit lane and areas.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.

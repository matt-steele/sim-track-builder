# Editor: quick area and road edits on large tracks (T-162, T-163, T-183)

**Done when:** On the Laguna Seca save with the 3D preview showing, moving a drivable area point shows in under 100 ms (was 283 ms) and changing a straight's length in under 150 ms (was 650 ms), with the terrain fit off the main thread, measured by scripts/time-edit.sh

**Status:** in review (PRs #242, #245, and the wrap-up PR)

## What exists now

- **Area ground per cluster:** `stb-core::ground::cluster` (`clusters`, `cluster_ground`,
  `solve_clusters`, `ground_mesh`, `GroundMesh::joined`). `Session::runoff_meshes`
  (`stb-godot/src/session/runoff_3d.rs`) keeps each cluster's ground in a
  `memo_set::MemoSet` keyed by its outlines, and the outlines themselves in a `Memo`
  keyed by the document (`Session::runoff_outlines`). `outlines` resolves areas side by
  side (`ground/outline/many.rs`).
- **Terrain fit off the main thread (T-183):** `terrain::conform_to_road` works row
  bands on threads; `terrain_session/background.rs` (`ConformJob`, `ConformQueue`,
  generation numbers) and `TerrainPreview.set_background / poll_ground / finish_ground /
  ground_busy`. `preview_view.gd` turns it on and polls in `_process`; screenshots call
  `finish_ground()`.
- **Smaller per-edit costs:** `Session::pit_scene` (kept per document), the Kerbs card's
  reused list buttons, the map's kerb blocks as one triangle array (`kerb_view.gd`
  `stripe_arrays`, `MapCamera.transform()`).
- **Timing:** `scripts/time-edit.sh` now also prints `preview_area_edit_ms` and
  `preview_road_edit_ms`. Laguna Seca, before and after this slice: selection 43 → 12 ms,
  map edit 43 → 18 ms, kerb edit with the 3D preview 77 → 40 ms, area point 283 → 52 ms,
  road change 650 → 83 ms (the refitted ground arrives about 0.1 s later).

## Follow-ups

- The area ground is still re-solved in full when the road changes (about 20 ms on
  Laguna across 4 threads) and uploaded to Godot as whole meshes per surface.
- A card refresh still re-reads everything on a selection (about 12 ms on Laguna, the
  Kerbs and Elevation cards the largest); per-kind revisions would let cards skip it.

# Kerbs: outside the track edge (T-160, follows T-020)

**Done when:** every kerb starts at the road edge and extends outward in the map, the 3D preview and the AC export (KERB collision included), the road keeps its full width, drivable areas, verge bands, grass and land start at the kerb's outer edge with no overlap or gap, and saved tracks get the new placement with no edits.

**Status:** in progress (PR stack open)

## What exists now

- A kerb runs from the road edge outward by its width (`stb-core::scene::kerb`, `vertex`); the road ribbon is no longer cut. `scene::outer_edges` gives where the ground beyond starts (kerb outer edge, or the road edge).
- The ground follows: grass bands (`scene/area.rs` `grass_range`), the land's circuit seam (`ground/land/sources.rs` `add_circuit(road, kerbs)`), area outlines, knots and clearance (`ground/outline.rs`, `ground/past_kerbs.rs`, `ground/place.rs` `locate_past_kerbs`, `ground/clearance.rs`). An area's offsets are measured from the kerb's outer edge; the whole boundary is laid out from the bare road edge, then each sample moves out by the kerb beside it.
- Seams meet exactly at kerb ends: `KerbBands::bends` lists where each kerb's width bends; the export adds a frame there (`Centreline::with_frames_at`) and thins across to the kerb edge (`Centreline::thinned_with`), and area seams add a vertex at each bend (`seam_distances`).
- A kerb's height tapers with its width at the ends (`KerbBands::cross_at`).
- `MAX_ROAD_SHARE` is gone: a kerb keeps its full width (0.3 to 3 m) however narrow the road.
- Editor: `Editor::fitting_kerb_bands` feeds the map, preview and export's areas; the map draws kerbs outside the edge (`stb-godot::session::kerb` `outline`) and picks them there (`kerb_at`).
- Nothing in the save changed, so every saved track gets the new placement on open.

## Follow-ups

- Walls placed closer to the edge than a kerb's width can stand on the kerb; wall placement still measures from the road edge.
- The 3D preview's ground keeps its 2 m level shoulder from the road edge, so a kerb wider than 2 m can be partly covered by rising ground in the preview only (the export's land meets it exactly).
- Visual goldens `ui_kerbs` and `ui_preview_kerbs` need refreshing by CI (`refresh-visual-goldens.yml`).
- Supervised AC drive still to do (from T-020).

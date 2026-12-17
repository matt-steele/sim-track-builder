# Terrain: landscape detail (washes, relief, landform colour)

**Done when:** on Cholla (desert) and Larkspur Downs (woodsy) the ground's colour follows the shape of the land, with drainage washes, rocky steep faces, erosion rills, crests, hollows and wandering patches painted in the region's style; the terrain beyond the editor's ground has knolls and swales instead of a smooth sheet; the editor's streaked heightmap margins no longer draw a comb of ridges round the track; same texture and vertex budget, every export check passes.

**Tickets:** T-97 (streaks), T-98 (landform colour), T-99 (relief detail); T-100 (rock outcrops) queued. Requirements FR-8, FR-9, FR-18, FR-22, NFR-4. From Matt's 17 Dec note 3 ("the broad canvas of the landscape feels a little too bare").

## What changed

- `stb_plus.terrain`: `heights` (streaked margins blurred), `relief` (`surface_samples`, `sample_grid`), `landform` (rise, convexity, washes by D8), `rills`, `weathering` (what each landform does, `LandformLook`), `detail` (relief noise on the terrain), `noise.point_noise`; `ground.GroundField` takes the landform and its style; `look.paint_terrain` takes the editor's ground as pieces.
- `assets/packs/tier2_terrain_*/pack.json`: a `landform` block each.
- `build/terrain_plan.py`: `ground_piece`.

## Status

See the PR for numbers and renders.

## Follow-ups

- T-100 rock outcrops on steep faces and crests.
- The editor's ground keeps its smooth (and in places streaked) shape: it is physics. A visual copy with relief, like the run-off's, would need care where cars leave the road.

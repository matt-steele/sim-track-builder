# Terrain: landscape detail (washes, relief, landform colour)

**Done when:** on Cholla (desert) and Larkspur Downs (woodsy) the ground's colour follows the shape of the land, with drainage washes, rocky steep faces, erosion rills, crests, hollows and wandering patches painted in the region's style; the terrain beyond the editor's ground has knolls and swales instead of a smooth sheet; the editor's streaked heightmap margins no longer draw a comb of ridges round the track; same texture and vertex budget, every export check passes.

**Tickets:** T-97 (streaks), T-98 (landform colour), T-99 (relief detail); T-100 (rock outcrops) queued. Requirements FR-8, FR-9, FR-18, FR-22, NFR-4. From Matt's 17 Dec note 3 ("the broad canvas of the landscape feels a little too bare").

## What changed

- `stb_plus.terrain`: `heights` (streaked margins blurred), `relief` (`surface_samples`, `sample_grid`), `landform` (rise, convexity, washes by D8), `rills`, `weathering` (what each landform does, `LandformLook`), `detail` (relief noise on the terrain), `noise.point_noise`; `ground.GroundField` takes the landform and its style; `look.paint_terrain` takes the editor's ground as pieces.
- `assets/packs/tier2_terrain_*/pack.json`: a `landform` block each.
- `build/terrain_plan.py`: `ground_piece`.

## Status

- Merged as #87 and #88. Cholla delivered from main at `e23b6f9`: build passes, 292 s, kn5 163.5 MB, zip 67.2 MB; paint time about 47 s of it (25 s before, the rills are the difference). Larkspur Downs export passes every check with the relief detail and temperate landforms (no open data there, so the far ground is flat plus the detail).
- Before/after sheets: `terrain-landscape-detail-washes-relief-landform-colour/cholla_before_after_*.png` in the project files.
- From the driver's seat the change is real but modest: the editor's own hills are physics and keep their smooth (in places streaked) shape, and paint alone can only do so much on them. T-108 proposes a render-only relief copy of that ground.
- The rills test (`test_grooves_are_thin_lines_in_zero_to_one`) checks that most ground sits between grooves (mean depth under 0.5) and that deep grooves cover under 40% of it. Why 0.4: a groove is `(1 - |n|)^1.5` of value noise, two octaves weighted 0.6 and 0.4; value noise spends about a third of its area within 0.35 of zero, which is where the sum passes 0.5, so the share sits near a third (33% on the test grid) for any seed. The first bound (0.3) was written for a sharper exponent (4) before the grooves were widened to read from the driver's seat.

## Follow-ups

- T-100 rock outcrops on steep faces and crests.
- T-108 relief on the editor's own ground (a render-only copy, faded to nothing at every road, kerb, run-off and wall edge).
- T-109 woodsy forest mass for Larkspur (Matt's Spa and Nurburgring references), T-110 greener temperate ground.

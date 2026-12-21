# Off-track ground model design (approved 2026-12-15)

Matt's concept: two off-track elements (drivable areas and land terrain) computed after the road, giving a complete ground model. The full design (interactive Calm Cards mockup, maths, physics, chunking) is in the project files at `mockups/ground-model/index.html`. Matt approved building from his notes and the proposal on 2026-12-15; the choices below are recorded for his morning review.

## Concept (Matt's words, refined)

- **Land terrain:** terrain points that can be added, removed and moved in plan, each with a height. The ground is the flat plane plus the sum of every point's deformation.
- **Drivable off-track areas:** a boundary curve that starts and ends on the track, with control points between that can be added, removed and moved in plan. Each point's default height is tangent to the nearest track edge's **elevation-resolved** angle (not the road profile) and can be offset; the offset is the point's own attribute.

## Calculation order

1. Track and pit plan shape (2D).
2. Track and pit Z profile, read as **2a elevation baseline**, then **2b road profile** (flagged; Matt to confirm).
3. Drivable off-track areas.
4. Land terrain points.
5. Stitch and export (one watertight ground, kn5 chunks, `surfaces.ini`, validator).

Each step reads only the steps above it, so an edit rebuilds its own step and those below, near the edit only.

## Maths

- **Default boundary height:** `h = z_edge(s) + d · tan(θ_baseline(s))`, where `s` is the nearest point on the area's road edge, `d` the plan distance out from it, `z_edge` that edge's baseline height and `θ` the baseline cross slope (rising towards the side the point is on). The road profile is ignored. A global `fadeBankingM` (off by default) can ease the carried slope to level.
- **Offsets:** each point stores `heightOffsetM` from its default, so it follows later elevation edits.
- **Boundary curve:** centripetal Catmull-Rom through start anchor, control points, end anchor. Heights along it: monotone cubic (PCHIP) over arc length; anchors sit at the real road edge.
- **Seam:** the area's inner edge takes the real road edge height (baseline plus profile), so there is no lip; the profile's difference fades across the area.
- **Interior:** a membrane (Laplace) solve with the seam and outer boundary fixed. No overshoot; with all offsets zero it reproduces the carried baseline plane exactly.
- **Layers:** overlapping areas on a side are layers, top wins for the surface; heights are solved once over their union, set only by the outermost boundary.
- **Terrain:** `ground(x, z) = base + Σ hᵢ · falloff(|p − pᵢ| / rᵢ)`, smooth falloff reaching zero at the radius. Blended into road and area edges by the existing conform step.

## Surfaces

`surfaces.ini` entries per type (starting values, to tune in Matt's AC test window): ROAD 0.99, RUNOFF (asphalt runoff) 0.97 with `IS_VALID_TRACK=0`, GRASS 0.60, GRAVEL 0.55 with damping 0.12, SAND 0.50 with damping 0.15. Mesh names `<sector><KEY><number>`. Land terrain is physical grass and replaces the fixed 30 m grass bands.

## Architecture

- `stb-core::ground`: `area` (model, boundary curve, default heights), `footprint` (layers, constrained Delaunay via the `spade` crate), `membrane` (solver), `landform` (terrain point sum), `stitch`, `chunk`.
- `GroundLayer` trait (`height_at`, `surface_at`, `dirty_tiles`), mirroring `RoadSurface`.
- Anchors and boundary points are track-relative (`layout::Station` plus road, side and offset); terrain points are world `x, z`.
- Saved in `.stbtrack` as `runoffAreas`, `terrainPoints` and `ground`.
- kn5: area meshes cut at road sector stations (about 100 m), split across if over the 60,000-vertex budget; terrain keeps 64-cell tiles, re-triangulated only where they meet a drivable edge. Shared edge vertices make the ground watertight.
- Terrain points replace the spike's freeform brushes; the heightfield becomes a cache rebuilt from saved points, which gives terrain undo and saving.

## Build plan

- **Drivable areas.** Done when: you can draw a gravel trap behind an asphalt runoff on the map, move and raise their points, save and reopen, and export a track whose areas have their own grip in AC and that passes `stb-validate`. PRs: G 1/5 core model and default heights, G 2/5 layers, triangulation and membrane, G 3/5 surfaces and chunked export, G 4/5 Godot map editing, G 5/5 3D preview.
- **Land terrain.** Done when: you can add, move, raise and remove terrain points, undo, save and reopen, and export a track whose hills meet the road and runoff with no gaps and that passes `stb-validate`. PRs: L 1/4 landform and saving, L 2/4 stitched terrain export, L 3/4 Godot editing, L 4/4 validator and timing.

Choices made on top of Matt's concept are in [`../decisions/ground-model.md`](../decisions/ground-model.md).

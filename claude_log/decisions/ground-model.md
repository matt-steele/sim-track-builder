# Ground model decisions

Reversible choices for the [off-track ground model design](../designs/ground-model.md), for Matt's review. Kept in its own file so parallel threads don't conflict in `DECISIONS.md`.

## Design (2026-12-15)

- **Step 2 "Z profile" = elevation baseline, then road profile.** Matches the approved road design. Matters because area default heights use the baseline alone.
- **"Elevation resolved angle" = the baseline cross slope at the nearest edge, carried outward;** grade comes in through the edge height. Alternative: the along-lap grade only.
- **Boundary point heights are offsets from the default,** so untouched points follow elevation edits. Alternative: absolute heights, which would leave runoff behind when a hill is raised.
- **Boundary points are track-relative; terrain points are world coordinates.** Areas follow layout edits; land stays put.
- **Area interiors are a membrane fill.** No overshoot, exact plane for default heights. Alternative: biharmonic (smoother at edges but overshoots and is slower).
- **Overlapping areas are layers, top wins;** one height solve over the union. Alternative: refuse overlaps (can't model asphalt strip plus gravel beyond).
- **Terrain points sum, as Matt wrote,** each a smooth bump with a radius. Alternative: spot heights the ground passes through exactly.
- **Terrain points replace the spike's freeform brushes;** land terrain (physical grass) replaces the fixed 30 m grass bands once L 2/4 lands.
- **`spade`** (MIT or Apache 2.0, pure Rust) for constrained Delaunay triangulation; the only new dependency.
- **Surface values are starting points** to tune in Matt's AC test window.

## Drivable areas, core and export (2026-12-15, PRs "Ground G 1/5" to "G 3/5")

- **This slice is the core and export half (G 1/5 to 3/5); map editing and the 3D preview (G 4/5, 5/5) are the next slice.** Why: the design's five PRs are too big for one small stack, and the core half can be checked end to end with a saved file and `stb-validate`. Its done-when: a `.stbtrack` with a gravel trap behind an asphalt runoff saves and reopens unchanged and exports a track whose areas have their own surfaces and heights and pass `stb-validate`.
- **Areas anchor to the main track only** (`"road": "track"`). The pit lane value can be added later without changing saves. Reverse: add a `RoadRef::Pit` variant.
- **A control point's default height uses its own station** (the place it is measured from), not a fresh nearest-point search. Its plan position is defined from that station, so they are the same place unless the point sits in a tight corner's shadow. Reverse: `Edge::height` in `ground/outline.rs`.
- **Every area needs at least one control point, 0.5 m to 500 m off the edge, with height offsets within ±100 m; at most 64 areas of 64 points each.** Limits bound memory and are named constants in `ground/area.rs`.
- **The `ground` save field (`baseHeightM`, `blendM`, `fadeBankingM`, `surfaces`) is left out for now.** `baseHeightM` and `blendM` belong to land terrain, and banking fade is off by default. Files that carry it keep it as an unknown field. Reverse: add a `GroundSettings` struct with those fields.
- **Removing an element drops the areas anchored to it** (undo brings them back), as for elevation points. **Reversing the track keeps each area on the same ground**: start and end swap, fractions count from the other end, the side flips and points run backwards.
- **Areas that do not fit the track when a file opens stay as an unknown field**, so saving writes them back as read (same rule as the pit lane and elevation points).
- **One triangulation for every area** (`spade`'s constrained Delaunay), with interior grid points 2 m apart on whole multiples of 2 m (so neighbouring areas share grid lines), kept at least 1 m from the outline. Where outlines cross, the new vertex takes the height along the edge being added. Reverse: `FILL_SPACING_M` in `ground/footprint.rs`.
- **Layers: the highest `layer` wins; on a tie the area later in the list wins.** Only vertices on the outside of the union are held at outline heights, so an inner area's raised points have no effect where it sits inside another area, as the design says ("set only by the outermost boundary").
- **The membrane uses cotangent weights, negatives clamped to zero, solved by Jacobi-preconditioned conjugate gradients** (relative tolerance 1e-12, at most 20,000 steps). On a Delaunay mesh the weights are already non-negative, which gives an exact plane for planar outline heights and no overshoot (both tested). Alternative: uniform weights (simpler, but they bend a plane on uneven spacing).
- **The `GroundLayer` trait (`height_at`, `surface_at`, `dirty_tiles`) waits for land terrain (L 1/4)**, when there will be a second layer to put behind it. Export works from the mesh directly. Reverse: add the trait over `GroundMesh`.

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

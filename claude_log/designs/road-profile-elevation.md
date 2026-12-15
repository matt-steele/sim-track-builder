# Road profile and elevation design (approved 2026-12-15)

Matt's concept, approved with all six added choices below. The full design (mockups, maths, pipeline) is in the project files at `mockups/road-profile/index.html`, with build notes from the pit lane and 3D threads in `mockups/road-profile/build-notes.md`.

## Concept

- **Profile mode:** profile slices placed anywhere on the lap (add, remove, slide). Each slice has a cross-section curve with presets (flat, crowned, camber left, camber right) and editable points. Slices blend smoothly along the whole lap.
- **Elevation:** elevation points edited in the 3D preview (add, remove, slide, set height), with a knob on each road edge.
- **Order:** the elevation baseline is computed first, then the profile is added on top.

## Maths

- `height(s, u) = baseline(s, u) + profile(s, u) × half-width`, with `u` from −1 (left edge) to +1 (right edge).
- Baseline: left and right edge heights, each a monotone cubic (PCHIP) through the points along the lap, linear across the road.
- Profile: each slice's curve evaluated on fixed columns across the road; each column blends along the lap with a periodic PCHIP. No overshoot, uneven spacing is fine, closed circuits wrap, open sections hold the end shape.
- Profile heights are stored as a fraction of the half-width, so a profile keeps its slope when the width changes.

## Choices approved

1. **Edge knobs are linked by default**; unlinking sets the edges separately (baseline banking).
2. **The profile pivots on the centreline** by default; a slice can pivot on its left or right edge instead.
3. **Banking shears rather than rotates**, so the road's footprint matches the 2D map (the surface is 15% wider at 30°).
4. **The default profile is flat**, so tracks without slices export as before.
5. **Elevation slice first, then road profile**, each its own thread and PR stack.
6. **Pit crossovers get heights and a clearance check (4.5 m) now**; bridge decks and tunnel walls are a later structures slice.

## Architecture

- New `stb-core::surface` module behind a `RoadSurface` trait (`height`, `section`, `dirty_range`); today's level road becomes `FlatSurface`.
- Anchors use `layout::Station { element, fraction }`, added by the pit lane's 4/5 PR and shared with pit merges.
- Saved in `.stbtrack` as `profileSlices` and `elevationPoints`.
- Pipeline: plan centreline, resolve stations, elevation baseline, profile blend, 3D frames (3D lap length), sector meshes of about 100 m, terrain conform with both edge heights (lower road wins at crossings), AI line and markers from the surface, validator.
- Live edits rebuild only `dirty_range` (points k−2 to k+2) sectors and `tiles_near` terrain tiles.
- Collision: road columns at most 0.75 m across, shorter steps where vertical curvature is high, normals from the surface maths.
- New validator warnings (named constants): grade over 20%, cross-slope twist over 1%/m, crests under a 60 m vertical radius, pit crossover clearance under 4.5 m.

## Build plan

- **Elevation** (takes T-018, the preview drawing the real export meshes). Done when: you can add, slide, raise and remove elevation points in the 3D preview, save and reopen them, and export a hilly track whose road, AI line, grid and terrain all follow the heights and that passes `stb-validate`. PRs: E 1/4 core surface, E 2/4 document, E 3/4 3D pipeline, E 4/4 Godot.
- **Road profile.** Done when: you can add, slide and remove profile slices on the map, pick a preset or edit points in the inspector, see the blended road in 3D, and export a crowned and cambered track that drives smoothly in AC. PRs: P 1/4 core, P 2/4 document, P 3/4 mesh detail, P 4/4 Godot.

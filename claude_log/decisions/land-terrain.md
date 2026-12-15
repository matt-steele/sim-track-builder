# Land terrain decisions

Reversible choices for the land terrain slice of the [off-track ground model design](../designs/ground-model.md), for Matt's review. Kept in its own file so parallel threads don't conflict.

Done when: you can add, move, raise and remove terrain points, undo, save and reopen, and export a track whose hills meet the road and runoff with no gaps and that passes `stb-validate`.

## L 1/4: terrain points and saving (2026-12-15)

- **Terrain points are saved as the design's JSON:** `terrainPoints: [{ id, x, z, heightM, radiusM }]`, world X and Z (plan north is `-z`). They are world positions, so removing elements or reversing the track leaves them where they are.
- **Bump falloff is `1 - smoothstep(d / r)`:** full height at the point, half at half the radius, zero slope at both ends, nothing past the radius. Alternative: a Gaussian (never quite reaches zero, so every point touches the whole map). Reverse: `ground::falloff`.
- **Limits:** at most 256 points; radius 10 m to 2,000 m (10 m is a few land grid cells, so a bump still reads as a hill); height within ±500 m; position within 50 km of the origin. Named constants in `ground/landform.rs`.
- **New points get a 40 m radius** (the design's example) unless the caller gives one.
- **The `ground` save field (`baseHeightM`, `blendM`) is still left out.** The base plane is 0 m and the blend a named constant; files that carry the field keep it as an unknown field. Reverse: add a `GroundSettings` struct.
- **Undo:** add and remove are one step each; a drag of one point's position, height or radius merges into one step (same 1 s window as other drags). Terrain edits skip the layout rebuild, as elevation edits do.
- **A file whose terrain points fail the checks keeps them as an unknown field**, so saving writes them back as read (same rule as the areas and elevation points).

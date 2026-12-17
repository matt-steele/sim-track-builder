# Run-off surfaces: photoreal gravel, sand and paved run-off

**Done when:** on Cholla r2, every RUNOFF, GRAVEL and SAND physics mesh is drawn by a visual copy in the kn5 and the .blend with a library material (a CC0 scan at its real tile size over a macro texture painted for the track: variation, edge wear, dust, ruts and rubber), the physics meshes are hidden by their render flags only, and the output checks and every preset's budgets pass in CI.

**Tickets:** T-58. Requirements FR-9 (CC0 textures), FR-13 (stock shaders), FR-22 (output checks), NFR-5 (open assets).

**Stack:** one PR in three commits (the session may push only its own branch).

1. `stb_plus.runoff`: styles, value noise, chart atlas, road-edge field, macro painting, the copies and the kn5 material and textures.
2. The run-off in the kn5 and the export: `polish_runoff` group, physics hidden by flags, output check (copies match the hidden meshes), CSP aliases, pack licences.
3. The run-off in the `.blend` (macro times scan, scan normals; covered physics left out of renders), decisions and this note.

## Status

- Cholla r2: 68 copies (30 paved, 23 gravel, 15 sand), 3 materials, 3 macro textures of 2048 px (0.10 to 0.14 m per texel); the run-off build adds about 5 s, encoding the macros about 7 s.
- `stb-plus export`: passes every output check; 340 draw calls (unchanged), 23 materials, 37 MB of textures against High's 1 GiB.
- Headless Blender build passes every check in about 95 s.

## AC look check (Matt's supervised run)

- Brightness of each surface against the road and the editor's ground (the macro levels are 0.82 paved, 0.92 gravel, 0.94 sand).
- Rubber streaks on paved run-off and ruts in gravel and sand: strength, width, how far out they reach.
- Detail scale (2.25 m gravel, 1.8 m sand, 3 m sealed asphalt) and repetition at driving speed.
- Whether the `detailUVMultiplier` near 100 to 120 shows float precision noise far from the origin.

## Next

- Painted run-off bands and service roads (need an area kind or rule from the editor).
- Soft edges where gravel meets grass (an alpha-blended fringe or a terrain mask).
- Lap-unrolled charts if texture memory gets tight.

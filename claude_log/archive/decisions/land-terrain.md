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

## L 2/4: the land in the export (2026-12-15)

- **The land is one constrained Delaunay triangulation** (`spade`, as the areas use) round the road, pit lane and areas, out to **100 m** past them (`LAND_MARGIN_M`). Every seam is a chain of constraint edges built from the neighbouring mesh's own vertices (the road ribbon's edge points, the pit ribbon's outline including its end columns, the area mesh's outside edges), so the land shares them exactly. Measured: road plus land has no open edge except the land's outer border. Alternative: the design's 64-cell heightfield tiles re-triangulated where they meet a drivable edge; one triangulation is simpler and stitches everywhere the same way.
- **Grid points 4 m apart** (`LAND_SPACING_M`) fill the land, kept outside the holes and at least 2 m from seam vertices. The square circuit's land is about 45,000 triangles and exports in about 0.1 s (release build). Adaptive spacing (coarser far out) is left for L 4/4 if timing needs it.
- **Heights: the seam's height out to a 2 m shoulder, then a smoothstep blend over 20 m to the natural ground** (the conform step's numbers; the design's `blendM` default). The natural ground is the flat plane at 0 m plus the terrain points' bumps, as Matt wrote. Consequence: on a hilly circuit with no terrain points the land is level at 0 m and climbs to the road over the blend, so a raised road sits on an embankment until terrain points shape the hills. Alternative: a base plane that follows the road (for example the elevation baseline carried outward); left for Matt to choose.
- **Where two seams cross, the vertex takes the height along the seam inserted later**: pit lane first, areas next, the road last, so the road always wins.
- **Holes use the even-odd rule per feature:** the road is its two edge loops (inside exactly one is on the road), the pit lane its outline, each area its outline. Triangles with a grid corner are land; ones with only seam corners are tested by their centre. Known limit: a self-crossing (figure-eight) circuit's crossing square would count as off the road; crossings need the 3D work anyway.
- **The areas' own road seams are not land seams.** The area mesh meets the road along its seam with its own vertices (2 m apart, from G 3/5), so the land skips those edges and stitches to the area's outer boundary only. The few millimetre T-junctions between areas and the road are unchanged from G 3/5.
- **Land replaces the grass bands in every editor export** (`SceneSpec.land`); the legacy `stb-export oval` command has no layout and keeps its bands. Land meshes are `GRASS`, chunked into 100 m squares like the areas, sharing one sector count per surface with them (`01GRASS…` numbers run on after the areas).
- **The pit lane is a hole, not ground sunk under it.** Its entry and exit sit beside or on the road, so its outline crosses the road edge; the road's height wins there.

## L 3/4: editing in the app (2026-12-15)

- **Terrain points are edited on the map, like profile slices:** a **Land terrain** card (Edit points, Add point, a list), dots with their number and a ring at the radius (warm for hills, cool for hollows) that you drag to move, and an inspector card with height and radius boxes (ranges from the core) and Remove. Delete removes the selected point. Alternative: edit in the 3D preview; the map is where the plan position is chosen, and the 3D preview already follows every edit.
- **A new point is 5 m high with a 40 m radius** (`NEW_POINT_HEIGHT_M`, `DEFAULT_RADIUS_M`), so it shows at once.
- **The 3D preview's ground now starts from the terrain points** (the flat plane plus their bumps on its 4 m grid, then fitted to the road). It is an approximation of the export: it does not stitch to areas or the pit lane. The T-054 spike's brush handle is still there; it is not saved, and a change to the terrain points rebuilds the ground, which clears brush sculpting. Follow-up: retire the brush handle once the drivable-area 3D preview (G 5/5) has merged, to avoid conflicting edits to `preview_view.gd`.
- **The map view chain gains `terrain_view.gd`** on top of `profile_view.gd`; `main.gd` uses it as the map. After merging with the drivable-area map view the chain is terrain, profile, line, start, pit, runoff, track. Picking a terrain point, a drivable area or a slice clears the other two selections.

## L 4/4: the ground-gap check and the terrain fixture (2026-12-15)

- **`stb-validate` gains a `ground-gaps` check (an error):** it finds every collision-mesh edge no other triangle shares, steps 2 cm past its middle, and reports ground there that is more than 5 cm (`GAP_TOLERANCE_M`) and at most 1 m (`MAX_STEP_M`) above or below. Nothing past the edge is the outer border; the same height is a T-junction (the area-road seams); more than 1 m is another level (a bridge, a pit lane passing under). Wall-steep triangles are skipped. Alternative: count open edges away from the border, which flags every harmless T-junction (Mugello has about 78,000 of them, from meshes laid edge to edge without sharing vertices).
- **Measured:** today's `main` export of the runoff circuit (grass bands) has 323 gaps of up to 1 m; with land it has none. Every CI fixture and the Mugello reference pass, so it is an error rather than a warning. Mugello's check takes about 1 s.
- **New CI fixture `terrain-circuit.stbtrack`:** the runoff circuit plus an infield hill (12 m, 80 m radius), a hill outside the back straight (18 m, 70 m) and a 4 m dip. It runs in `scripts/validate-exports.sh` and in the golden test, which also checks it reopens with the same points.
- **No adaptive grid spacing:** the terrain circuit exports in about 0.25 s (release build), so the 4 m grid stays.

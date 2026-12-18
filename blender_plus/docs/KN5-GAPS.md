# What is still missing for a `.kn5` export

Written for the first slice ("Pipeline: Cholla fixture to headless .blend"). The `.blend` exists and passes its checks; this is the list of what stood between it and a `.kn5` that loads in Assetto Corsa 1 and Formula Libre. Items 1, 3 to 10 are closed; the rest is below.

## Decided

1. **The physics road is also drawn.** STB writes one kn5 in which the physics meshes (`01ROAD1`, `01KERB…`, `01GRASS…`) are mostly visible and renderable, so a new visual road on top of them z-fights. **Decided 2026-12-17 (Matt): option (b).** The export may clear exactly two bytes on a physics mesh, `visible` and `renderable`; every other byte passes through unchanged. The passthrough hash (`passthrough_sha256`, used by `physics_manifest`) masks those two flags, so hiding a mesh passes the check and any other change fails it. Options not taken: (a) a separate physics kn5, which doesn't stop the z-fighting on its own; (c) asking STB to export with the flags off. Note: some fixture physics meshes already have `visible` off and `renderable` on.

## Closed by "KN5 export: Cholla polished track to kn5"

3. **kn5 writer.** Done: `stb_plus.core.write_kn5` encodes every record from parsed values. All four fixture kn5 files (Cholla 08b5e09 and r2, Aurelia cape and hillclimb) read then write back byte-for-byte (`tests/test_kn5_writer.py`), and it refuses meshes over 65,535 vertices, out-of-range indices and material ids.
7. **Normals and tangents for the road.** Done: area-weighted vertex normals from the conformed grid and UV-derived tangents (`stb_plus.build.kn5_road`). On Cholla r2 the first road vertex, its normal, UV and tangent match the editor's own first road vertex.
8. **Back to the kn5 frame.** Done: the kn5 is written straight from the conformed grid in the build plan, which is in the kn5 frame (`docs/decisions/`).
9. **models.ini and the folder.** Done, as one kn5: the polished road goes into the editor's kn5 under a `polish_road` dummy, so `models.ini`, `data/`, `ai/`, `ui/` and `map.png` are copied unchanged and the main kn5 keeps the folder's name. A second visual kn5 can come later (`docs/decisions/`).
10. **Output validation.** Done: the written folder is read back and checked (`stb_plus.build.output_problems`): physics passthrough with only the render flags masked, replaced meshes hidden, every other node record unchanged, every hidden triangle covered by the polished road, the vertex limit, the road being graphics only by the naming rules, and every other file byte-identical. Each check is proven on broken output in `tests/test_build_export.py`. Running STB's `stb-validate` binary as a second check still needs Matt's OK.

What the export writes: `stb-plus export DOC.json PACKAGE OUT_DIR` writes `OUT_DIR/<track id>/`, and the Blender build writes the same folder beside the `.blend` (CI uploads both). Only the `ROAD` physics meshes are hidden (the kerbs sit outside the road on Cholla r2); the new road uses the editor's road material and UV mapping until Tier 1 materials land.

## Still open

### Needs a decision from Matt

2. **Formula Libre compatibility profile** (brief open question 6, T-11): which shaders, UV sets, vertex colours, LODs and extension files it reads, and whether it reads `models.ini`. It decides 4 and 5 below.

### Tier 1 materials (closed by "Tier 1 materials: textured road with baked AO in the kn5")

4. **Materials for AC shaders.** Done in "Tier 1 materials: textured road with baked AO in the kn5": the polished road has its own `ksPerPixelMultiMap_NMDetail` material (stock), with the CC0 asphalt pack as its detail over a road atlas whose UVs are isotropic (`stb_plus.build.road_atlas`, `docs/decisions/`). The pack's licence ships in `LICENSES/`, and the output check refuses a non-stock shader or a missing or unreadable texture.
5. **AO has nowhere to go.** Done: a kn5 v6 vertex has one UV set and no vertex colours, so the road's one UV set is the road atlas. Blender bakes AO into the 2048-texel atlas image, and that image becomes the road material's diffuse (BC3, alpha 0) with the asphalt as its detail. On Cholla r2: 12 cm per texel, darkest texel 112 of 255 beside the wall near the start, the bake adds about 50 s to the build. `stb-plus export` (no Blender) writes neutral AO, and the report's `aoBaked` says which. A CSP overlay can add finer AO later.
6. **DDS encoder.** Done in "Tier 1 materials: textured road with baked AO in the kn5": `stb_plus.core.encode_dds` writes BC1 and BC3 with a full mip chain in the editor's layout, and `decode_dds` reads them back for checks.

### Package and checks

11. **Budgets and presets** (Low, Medium, High) and their numbers, measured on the reference GPU (open question 8).
14. **The AC and Formula Libre load test.** AC1 passed on 17 Dec: Matt loaded the package from `main` at 25ffa0f (the polished road with the editor's material) and reported it works great (T-22). Formula Libre isn't confirmed yet, and the Tier 1 road (textures and baked AO) needs its own look check; the slice note lists what to look at.

## Not built yet (later tiers, listed for completeness)

12. **Kerbs, walls, areas and terrain** are still the physics meshes, drawn with the editor's materials. On Cholla r2 the kerbs sit just outside the road grid (6.0 to 7.2 m from the centreline), so they stay drawn and nothing z-fights. Tier 2 rebuilds them from `kerbs`, `walls` and `areas` by id and `sRange`, and terrain from `terrain_heights_f32le.bin`.
13. **Contract findings from the Cholla r2 packet.** `profile` heights don't match the physics road: the physics banking is about 6 times the profile values, with the opposite sign (row at s = 1661 m: profile ±0.06 m, physics ∓0.36 m at the edges). So `h` is either per unit of `u` times the half width or the sign convention differs. The road conforms to the physics either way, so the build doesn't depend on it. Proposed for `docs/proposals/` as a schema clarification. On banked rows the physics edge also sits up to about 1 cm inside the document's level half width, because the half width is measured along the slope. The build pulls those edge vertices in, and the report counts them.

## Checked against the AC track guide

The [assettocorsamods.net "Build your first track" guide](https://assettocorsamods.net/threads/build-your-first-track-basic-guide.12/) is community knowledge, so it was checked against the Cholla r2 export rather than trusted:

- **Spawn height.** The guide says to put spawns 1 to 2 m above the track. The STB export puts every `AC_START`, `AC_PIT` and `AC_HOTLAP_START` 0.60 m above the physics ground (measured with `stb_plus.build.driving_surface`), and Mugello is 0.56 to 0.71 m. The writer keeps the editor's dummies as they are, so nothing changes here.
- **Spawn axes.** Y up and Z forward, as the guide says. The Cholla dummies' matrix rows are Y about (0, 1, 0) and Z along the road.
- **Naming.** `<ID><KEY><suffix>`, physical only when ID is above 0, one surface key per name, `WALL` anywhere makes a wall, and no leading zeros in `AC_PIT_n`. All of these already match `stb_plus.core.naming` and the export.
- **The main kn5 is named after the folder, in lowercase.** This affects item 9.
- **The guide doesn't cover** hiding collision meshes, multiple kn5 files, `models.ini`, DDS formats, vertex limits or LODs. Item 1 was settled by Matt instead (render flags), and `AC1_FORMAT_NOTES.md` upstream stays the reference for the rest.

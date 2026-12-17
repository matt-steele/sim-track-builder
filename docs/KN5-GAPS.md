# What is still missing for a `.kn5` export

Written for the first slice ("Pipeline: Cholla fixture to headless .blend"). The `.blend` exists and passes its checks; this is the list of what stands between it and a `.kn5` that loads in Assetto Corsa 1 and Formula Libre. Ordered by what blocks most.

## Needs a decision from Matt

1. **The physics road is also drawn.** STB writes one kn5 in which the physics meshes (`01ROAD1`, `01KERB…`, `01GRASS…`) are visible and renderable. A new visual road on top of them z-fights. Hiding them means changing their `visible`/`renderable` flag bytes, which breaks "pass through byte-for-byte". Options:
   - (a) Split into a physics kn5 (every physics node record copied byte-for-byte, but drawn) and a visual kn5. This doesn't fix the z-fighting on its own.
   - (b) Allow exactly one change, the render flags on physics meshes, and check that every other byte is unchanged.
   - (c) Ask STB to export the physics road with render flags off when a polish stage follows.

   (b) is the smallest change. It needs Matt's OK because it relaxes a fixed decision.
2. **Formula Libre compatibility profile** (brief open question 6): which shaders, UV sets, vertex colours, LODs and extension files it reads. It decides 4 and 5 below.

## Writer work (this project)

3. **kn5 writer.** Only a reader exists. The writer needs to emit the header, textures, materials and the node tree, and copy physics and marker nodes as their raw records (the reader keeps them). It must pass a byte-for-byte read-then-write round trip on the three fixture kn5 files before it writes anything new.
4. **Materials for AC shaders.** The Blender asphalt is procedural nodes, which a kn5 can't carry. It needs mapping to stock shaders (`ksPerPixel`, or `ksMultilayer_fresnel_nm` like STB's road) with textures baked from the procedural material, or CC0 textures (Poly Haven, ambientCG) with licence files.
5. **AO has nowhere to go.** A kn5 v6 static vertex is position, normal, uv and tangent. There are no vertex colours and no second UV. The baked AO (now a colour attribute) has to be baked into each chunk's diffuse or macro texture instead, or carried by a CSP extension on top of a vanilla base.
6. **DDS encoder.** Textures must be DDS (BC1/BC3 plus mipmaps). There's no encoder in Python yet. Options: write one (BC1 is small), or use a permissive library and record it in THIRD_PARTY_NOTICES.
7. **Normals and tangents for the road.** The grid has positions and UVs. The writer needs per-vertex normals (from the conformed surface) and tangents (along the UV u axis).
8. **Back to the kn5 frame.** `stb_plus.build.from_blender` exists and round-trips exactly. The writer has to use it, or write straight from the plan, which is already in kn5 space before conversion.

## Package and checks

9. **models.ini and the folder.** Add the visual kn5 next to the physics one. Copy `data/`, `ai/`, `ui/` and `map.png` unchanged. Keep the main kn5 named after the folder (AC rule).
10. **Output validation.** Compare the physics record hashes (`physics_manifest`) before and after on the written kn5, not just the `.blend`. Also check names, surfaces, the 65,535-vertex limit per mesh (road chunks are about 2,600) and marker dummies. STB's `stb-validate` binary could run as an external check if Matt agrees, since running it isn't importing STB code.
11. **Budgets and presets** (Low, Medium, High) and their numbers, measured on the reference GPU (open question 8).

## Not built yet (later tiers, listed for completeness)

12. **Kerbs, walls, areas and terrain** are still the physics meshes drawn with flat colours. The road grid spans the kerb strips and follows the kerbs' raised shape there. Tier 2 rebuilds them from `kerbs`, `walls` and `areas` by id and `sRange`, and terrain from `terrain_heights_f32le.bin`.
13. **Contract findings from the Cholla r2 packet.** `profile` heights don't match the physics road: the physics banking is about 6 times the profile values, with the opposite sign (row at s = 1661 m: profile ±0.06 m, physics ∓0.36 m at the edges). So `h` is either per unit of `u` times the half width or the sign convention differs. The road conforms to the physics either way, so the build doesn't depend on it. Proposed for `docs/proposals/` as a schema clarification. On banked rows the physics edge also sits up to about 1 cm inside the document's level half width, because the half width is measured along the slope. The build pulls those edge vertices in, and the report counts them.

## Checked against the AC track guide

The [assettocorsamods.net "Build your first track" guide](https://assettocorsamods.net/threads/build-your-first-track-basic-guide.12/) is community knowledge, so it was checked against the Cholla r2 export rather than trusted:

- **Spawn height.** The guide says to put spawns 1 to 2 m above the track. The STB export puts every `AC_START`, `AC_PIT` and `AC_HOTLAP_START` 0.60 m above the physics ground (measured with `stb_plus.build.driving_surface`), and Mugello is 0.56 to 0.71 m. The writer keeps the editor's dummies as they are, so nothing changes here.
- **Spawn axes.** Y up and Z forward, as the guide says. The Cholla dummies' matrix rows are Y about (0, 1, 0) and Z along the road.
- **Naming.** `<ID><KEY><suffix>`, physical only when ID is above 0, one surface key per name, `WALL` anywhere makes a wall, and no leading zeros in `AC_PIT_n`. All of these already match `stb_plus.core.naming` and the export.
- **The main kn5 is named after the folder, in lowercase.** This affects item 9.
- **The guide doesn't cover** hiding collision meshes, multiple kn5 files, `models.ini`, DDS formats, vertex limits or LODs. So item 1 stays open, and `AC1_FORMAT_NOTES.md` upstream stays the reference for the rest.

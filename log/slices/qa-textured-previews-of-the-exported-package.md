# QA: textured previews of the exported package

**Done when:** `scripts/blender/preview.sh` renders the aerial and five chase views of an exported AC package with EEVEE, drawing every mesh AC shows up close with its own textures (editor kerbs, walls and paint, props, run-off and ground details included), and the Blender CI job renders them as a smoke test.

**Tickets:** T-75 (QA: previews flatten run-off and some textures, props as white blocks). Builds on #79 (the editor's uncompressed DDS decode).

**Stack:** one PR on `main`, after #79.

## Status

- `stb_plus.visual.kn5_preview` (no `bpy`): `preview_meshes` (active, visible, renderable, `lod_in` 0; node matrices and the model's offset; Blender frame) and `preview_material` (diffuse; NMDetail diffuse times detail at `detailUVMultiplier`; multilayer diffuse times the mask-weighted four details at `multR..multA`; alpha cut at `ksAlphaRef` or blended).
- `stb_plus.blender.preview`: images decoded from the kn5's own DDS (top row at v = 0, so the kn5's UVs need no flip), node materials, a sun and a plain sky, EEVEE, Standard view transform; cameras from `views_for` with five chase fractions. `snapshot.make_camera` and `point_camera` are shared.
- Cholla r2 (export of this branch): 6 views at 640 x 360 with 4 samples in about 6 minutes on 4 cores; 320 x 180 with 1 sample (the CI smoke step) in about 1.5 minutes.

## Not in this slice

- Normal maps, `txMaps` (wear gloss) and specular are left out, so the road reads flatter than in AC.
- EEVEE reports a full shadow buffer on Cholla (about 2,250 of 2,048 shadow tiles); a few far shadows may drop.

# Texture quality research decisions

Choices made in the texture quality research thread (2026-12-15), for Matt's review. This was research only: **no build slice is approved yet**. The full proposal, with prototype pictures and scripts, is the project file `texture-quality/PROPOSAL.md`.

## What was found

- Every material we export is `ksPerPixel` with one 512 px value-noise diffuse texture, tiled every 8 to 10 m, stored as uncompressed 32-bit DDS. There are no normal maps, detail layers or large-scale variation.
- Mugello (measured from its `.kn5`) builds road, terrain and kerbs from one recipe: a large macro diffuse image over the whole surface, times small tiled detail textures picked by a mask (`ksMultilayer`, `ksMultilayer_fresnel_nm`), with detail normal maps; gravel uses `ksPerPixelMultiMap_NMDetail`. 91 of its 112 textures are DXT compressed.
- Our shader mapping and Godot shaders already read `ksMultilayer` and detail textures. Detail normal maps (`txDetailNM`, `txNormalDetail`) are the gap.

## Recommendations (reversible until a slice is approved)

- **Adopt the macro times detail recipe** for road, terrain, areas and kerbs, rather than only making the single diffuse textures better. Alternative: higher resolution diffuse textures alone, which keeps the visible tile grid and the flat lighting.
- **Source images fill the recipe's slots**: an aerial image becomes terrain macro colour and, by colour clustering, the mask; a photo of a surface becomes a tileable detail texture with derived normal, specular and occlusion maps. With no image, the slots are filled procedurally (road wear along the racing line, terrain colour drift).
- **Plain image maths in the Rust core, no machine learning**: flat-field de-lighting, a cheapest-seam fold to make a photo tile, image quilting or Embark's `texture-synthesis` method to grow small photos, height from brightness for normal maps, k-means for the mask. A numpy prototype ran all of it in about 10 seconds. Alternative: optional ONNX models, deferred because of size and model licences.
- **Compressed DDS (BC1/BC3) comes first**, by `texpresso` (MIT, pure Rust) or our own encoder. Without it a 4,096 px macro image is 89 MB. `intel_tex_2` is ruled out: it wraps prebuilt native binaries.
- **The background photo is not assumed to be imagery.** The Laguna review file's photo is a topographic map, so ground colour needs its own image slot that the user chooses.
- **Stock AC shaders only.** Custom Shaders Patch extras (for example GrassFX through an optional `extension/ext_config.ini`) are additive and ignored by stock AC and Formula Libre.
- **Blender stays off the texture path.** It adds nothing to photo-to-texture work and would be the first external tool. The one useful bake (ambient shadow on terrain) is simple to do in Rust. Revisit Blender as an optional round trip for scenery objects.
- **Imagery licences**: Sentinel-2 (open, attribution) and USGS NAIP (public domain) are safe to ship in a track; map-site screenshots are not. The app should say so and write the attribution into the export.

## Proposed order, when approved

1. Texture foundation: BC1/BC3, multi-sampler materials, multilayer and detail shaders in the export, detail normal maps in our Godot shaders, macro plus detail UV layout.
2. Better look with no photos: road wear strip, terrain variation and baked ambient shadow, procedural normal and specular maps.
3. Material from a photo.
4. Ground colour from aerial imagery.
5. Optional Custom Shaders Patch config.

## Open for Matt

- Whether to bundle a CC0 scanned starter texture library (about 20 to 40 MB) as the defaults.
- Whether the app should download satellite imagery itself or only take user-supplied images.
- The default texture budget of an export (suggested: about 40 MB).

## Caveats

- The prototype's before and after pictures come from a stand-in renderer using AC's multilayer formula. Nothing has been through our exporter, AC or Formula Libre yet.
- Quilting chopped long grass blades in the prototype; structured surfaces need the multiresolution method or a larger photo.
- The macro plus detail UV layout changes the meshes' UVs and needs an AC test on Matt's PC.
- No formal patent search was done; the methods are published academic ones from 2001 to 2003 or earlier.

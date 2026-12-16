# Road mesh and materials: multilayer texture foundation (T-165)

**Done when:** an export whose road and land use multilayer materials with BC-compressed macro, mask, detail and detail-normal textures passes stb-validate and draws in the 3D preview

**Status:** in progress (1/3 merged as #206; 2/3 shader maths in review; 3/3 multilayer export and UV layout)

## What exists now

- `stb-core::texture::encode_dds_as(image, DdsFormat)` writes BC1 (`DXT1`) and BC3 (`DXT5`)
  DDS with full mip chains; `decode_dds` reads them back. The block encoders are our own
  (`texture/dds/colour_block.rs`, `alpha_block.rs`): a principal-axis range fit, about
  11 ms per 512 px texture, under 2/255 mean error on the procedural textures.
  `encode_dds` still writes uncompressed BGRA.
- Our Godot track shaders follow AC's real multilayer maths (world-space detail tiling,
  unnormalised mask, alpha-scaled and fresnel highlights) and read detail normal maps
  (`txDetailNM` with `detailNMMult`, `txNormalDetail` with `detailNormalBlend`); the
  mapping is in `stb-core::shading::table` and `docs/shaders/AC_MAPPING.md`.

- The export writes multilayer road, pit lane and grass (`ksMultilayer_fresnel_nm`) and
  `ksPerPixelMultiMap_NMDetail` runoff, gravel and sand, with BC-compressed macro, mask,
  detail and detail normal textures (`export/textures/kinds.rs`,
  `scene/material/recipes.rs`). The table is in `docs/shaders/AC_MAPPING.md`.
- UV layout: `mesh::RoadAtlas` and `AtlasRun` (road and pit lane), `mesh::PlanFrame`
  (grass), built by `scene::TextureLayout`; the 3D preview builds the same layout
  (`TerrainSession::texture_layout`).
- `stb-validate` has a `materials` check for layered materials' samplers and tiling.

## Follow-ups

- AC check of the UV layout and the new materials on Matt's PC, supervised (T-166):
  detail tiling, detail normal Y direction, fresnel look, nothing black or transparent.
- The preview measures the road from its first frame while the export may start the lap
  at the timing line, so atlas pieces can differ between the two; slice 2 must align
  them before painting wear.
- Grass-area UVs in the preview's runoff memo do not change when only the road moves
  (the land square follows the road's box), so they can be stale until the next edit.

- Slice 1 of the texture quality proposal; slice 2 (better look with no photos) carries
  Matt's wear rules: wear over the AI line, darker where g-loads are high and under braking.

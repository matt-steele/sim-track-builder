# Road mesh and materials: multilayer texture foundation (T-165)

**Done when:** an export whose road and land use multilayer materials with BC-compressed macro, mask, detail and detail-normal textures passes stb-validate and draws in the 3D preview

**Status:** in progress (1/3: BC1/BC3 DDS)

## What exists now

- `stb-core::texture::encode_dds_as(image, DdsFormat)` writes BC1 (`DXT1`) and BC3 (`DXT5`)
  DDS with full mip chains; `decode_dds` reads them back. The block encoders are our own
  (`texture/dds/colour_block.rs`, `alpha_block.rs`): a principal-axis range fit, about
  11 ms per 512 px texture, under 2/255 mean error on the procedural textures.
  `encode_dds` still writes uncompressed BGRA.

## Follow-ups

- Slice 1 of the texture quality proposal; slice 2 (better look with no photos) carries
  Matt's wear rules: wear over the AI line, darker where g-loads are high and under braking.

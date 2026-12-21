# Walls and barriers: diffusion layers in Track Polish (T-022)

**Done when:** A Metal barrier with 1 to 3 diffusion layers and a tyre wall with urethane facing both appear correctly in a polished Cholla export

**Status:** merged (this PR, on top of #572)

## What exists now

- Schema `stb-intermediate` 0.1.6 (`docs/schema/stb-intermediate/0.1.6`): a wall may carry `layers` (0 to 3, metal barrier only) and `adSurface`; `export/intermediate/features.rs` writes them only when set. The Blender pin moved to 0.1.6.
- `blender_plus/.../build/barrier_parts.py` `parts_for(kind, layers, ad)`: per layer a grey crash block (swept sections `crash_N`) and red standoff blocks (placed boxes, 0.5 m long every 1.2 m), the rails (`armco_N`) and posts behind the last layer; the outermost crash block takes `polish_crash_ad` when `adSurface`. `BarrierFrame` carries `layers` and `ad`; sizes match `wall/layers.rs`.
- The tyre wall's facing sheet uses `polish_urethane` (black, bolts in a grid, 0.5 m apart).
- Edges pack: roles `crash`, `standoff`, `crashAd`, `urethane`, drawn by `scripts/assets/build_diffusion_textures.py` (no downloads, no brands or lettering; manifest entries marked `procedural`). Materials are flat `ksPerPixel`.
- Tests: `tests/test_build_barriers.py`, `tests/test_diffusion_textures.py`, the schema and features tests in `stb-core`.

## Follow-ups

- Not run in Blender or AC here (no Blender in the build environment): the groups take the new sections and boxes as data, so a polished Cholla export with a layered barrier needs Matt's look in AC.
- Layers on walls drawn by map points are still not exported (they are not in the intermediate at all yet).

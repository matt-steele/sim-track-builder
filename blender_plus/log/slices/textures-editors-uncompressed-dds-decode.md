# Textures: the editor's uncompressed DDS decode

**Done when:** `decode_dds` and `check_dds` read the editor's uncompressed RGBA textures (Cholla r2's `kerb.dds`, `wall_*.dds`, `paint_*.dds`) with their real colours, every mip level, and refuse layouts they cannot follow by name; BC1 and BC3 output is byte-identical.

**Tickets:** T-75 (QA report 2026-12-17, finding 7).

**Stack:** one PR on `main`.

## Status

- `core.dds_raw`: `raw_layout` (24 or 32 bits per texel, each mask one whole byte; alpha only with `DDPF_ALPHAPIXELS`), `raw_level_bytes`, `decode_raw`.
- `core.dds`: the header now reads the bit count and masks; `DdsInfo.raw` and `DdsInfo.level_size`; `read_info` takes `DDPF_RGB` formats; the encoder writes the same bytes as before (the masks stay zero).
- Cholla r2: all 23 kn5 textures decode; kerb mean RGB (216, 131, 126), yellow paint (235, 190, 20).

## Not in this slice

- An in-repo preview renderer from the exported kn5 (the QA renders were made with a script outside the repo); previews that decode textures now get the editor's kerb, wall and paint colours.

# Tier 1 materials: textured road with baked AO in the kn5

**Done when:** the Cholla export's polished road draws with a stock AC shader that tiles a CC0 asphalt pack (licence file shipped) over a baked AO texture, both written by this project's own DDS encoder, and the output checks prove it in CI.

**Tickets:** T-17 (rebuild into the same folder), T-18 (DDS encoder), T-19 (CC0 pack and licence check), T-20 (textured road), T-21 (baked AO). Requirements FR-9, FR-10, FR-13, FR-22, NFR-4, NFR-5, NFR-7. KN5-GAPS items 4 to 6.

**Stack:** #9 (merged), then #10, #11, #12 and PR 5, each based on the one before. #13 is separate (the AC package as its own CI artifact).

1. Rebuilds replace their earlier export; never the source package (T-17).
2. DDS encoder, BC1 and BC3 with mips, matching the editor's layout (T-18).
3. `assets/packs/tier1_asphalt` (Poly Haven "Asphalt Track", CC0), PNG reader, licence gate (T-19).
4. Road atlas and the `ksPerPixelMultiMap_NMDetail` road material; licence in `LICENSES/` (T-20).
5. AO baked into the atlas in Blender and written as the road's diffuse (T-21).

## Status

- Cholla r2, Blender build: 17 chunks, atlas 250 m square at 12 cm per texel, `detailUVMultiplier` 124.9, AO darkest 112 of 255 (beside the wall near the start), every check passes, about 75 s.
- `stb-plus export` without Blender: the same road with neutral AO (`aoBaked: false`), about 21 s.

## For Matt's AC and Formula Libre test window

The untextured package (main at 25ffa0f) already loads in AC1 ("works great", T-22). These checks are for the Tier 1 road.


- Load `cholla_ridge/` from the CI artifact `cholla-ridge-ac`, then drive a lap.
- Check the asphalt: brightness (levelled to the editor's road, gain 2.95), tiling at 2 m, and no seams at chunk joins (every 200 m).
- Check the bumps under a low sun. If they look inverted, switch the pack's normal map from `nor_dx` to `nor_gl` (DECISIONS.md).
- Check the AO near the wall at the start, and that the road edges carry no dark line.
- Check whether Formula Libre draws `ksPerPixelMultiMap_NMDetail` the same way (T-11).

## Next

- Formula Libre profile (T-11) decides whether the road keeps this shader.
- Tier 2 rebuilds kerbs, walls and terrain. Ground can use the same atlas approach.

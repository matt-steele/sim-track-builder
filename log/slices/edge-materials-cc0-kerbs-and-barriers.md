# Edge materials: CC0 kerbs and barriers in the kn5

**Done when:** on Cholla r2 every kerb and barrier draws with a stock AC1 shader over the CC0 `tier2_edges` pack (licence shipped, licence check passing), with UVs in real-world scale, in the kn5 and the `.blend` alike, and the output checks prove the textures are embedded and readable.

**Tickets:** T-34 (PNG inflate cap), T-35 (edges pack and texture recipes), T-36 (edge materials in the kn5 and the `.blend`). Requirements FR-7, FR-9, FR-13, FR-22, NFR-4, NFR-5, NFR-12.

**Stack:** each PR based on the one before.

1. The PNG reader caps what it inflates (reviewer follow-up, T-34).
2. Texture recipes (shrink, level, paint, chain link) and `assets/packs/tier2_edges` from Poly Haven (T-35).
3. UVs in metres, the pack's materials appended to the road's kn5, licence, texture checks, CSP roles (T-36).
4. The `.blend` draws the same pack textures; decisions and this note (T-36).

## Status

- `stb-plus export` on Cholla r2 passes every output check with 40 edge meshes; five materials and nine textures appended.
- Blender build on Cholla r2 passes (about 81 s with the AO bake); preview renders show the kerb blocks, concrete, steel rail and posts, tyre bands and chain link.

## Next

- Queue for Matt's AC window: the kerb and barrier look, the stripe phase, the chain link at distance (alpha-tested mips thin out), and the colours in `docs/DECISIONS.md`.
- Swap painted sources for scanned ones when the reference and asset library has them.

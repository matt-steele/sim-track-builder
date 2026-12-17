# Asset library

Materials, surfaces and trackside models a build can pick from, chosen from the research in
`docs/reference/`. Nothing in the pipeline uses the library yet; the terrain, scatter, edge and
props stages integrate it (tracker tickets).

| Path | What it is | Checked by |
| --- | --- | --- |
| `catalogue.json` | Material recipes on stock AC1 shaders: shader, every sampler (a pack role or a flat colour), every setting, regions, real tile size. | `scripts/checks/library.py` (`stb_plus.library.catalogue_problems`) |
| `packs/<name>/` | Style packs in the same format as `assets/packs/` (`pack.json`, licence file, DDS textures). CC0 only. | `scripts/checks/licences.py` |

Load it with `stb_plus.library.load_catalogue()`; `Catalogue.for_region("temperate")` lists the
materials for a region (plus the ones tagged `any`).

## Rules

- Stock AC1 shaders only (`stb_plus.library.SHADERS`, all in `profiles/ac1.json`), with every
  setting the editor writes for that shader, so a material never needs CSP.
- Third-party textures: CC0 only (Poly Haven), each pack with its licence file and every source
  pinned by URL and checksum.
- Own-work assets (models, generated textures) are code in `src/stb_plus/library/`, built at
  export time; they ship under the project's licence and add no file to check.
- No real brands, logos or circuit artwork.

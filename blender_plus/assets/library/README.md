# Asset library

Materials, surfaces and trackside models a build can pick from, chosen from the research in
`docs/reference/`. Nothing in the pipeline uses the library yet; the terrain, scatter, edge and
props stages integrate it (tracker tickets).

| Path | What it is | Checked by |
| --- | --- | --- |
| `catalogue.json` | Material recipes on stock AC1 shaders: shader, every sampler (a library pack role, a shared style pack role, a flat colour, a track or a generated texture), every setting, regions, real tile size. | `scripts/checks/library.py` (`stb_plus.library.catalogue_problems`) |
| `edge_detail.json` | Relief baked into each edge material's normal map: the `STB Edge Relief` node group's inputs per material (seams, flutes, grain per texture tile) and the bake's reach. | `stb_plus.build.load_edge_detail` (contract and ranges) |
| `blend/` | `.blend` libraries (NFR-24): `stb_bake_slots.blend`, the stock shaders' slots node groups and template materials that builds append; `library.json` records its version, Blender, sha256 and each group's inputs. Rewritten by `scripts/assets/build_blend_library.sh`. | `scripts/checks/library.py` (`stb_plus.bake.library_problems`), `tests/blender/test_slots_library.py` |
| `packs/<name>/` | Style packs in the same format as `assets/packs/` (`pack.json`, licence file, DDS textures). CC0 only. | `scripts/checks/licences.py` |

## Packs

| Pack | Roles | Use |
| --- | --- | --- |
| `surfaces_temperate` | grass, scrub, bare, detailNormal | `ground_temperate` (Spa, Silverstone, Nürburgring look) |
| `surfaces_mediterranean` | grass, scrub, bare, detailNormal | `ground_mediterranean` (Barcelona, Mugello, Portimão) |
| `surfaces_arid` | grass, scrub, bare, detailNormal | `ground_arid` (Bahrain, Cholla Ridge) |
| `surfaces_runoff` | gravelTrap, sandTrap, serviceRoad (+ `Normal`) | gravel and sand traps, service roads |
| `surfaces_structures` | concrete, cladding (+ `Normal`) | `prop_concrete`, `prop_cladding` (marshal posts, grandstands, roofs) |
| `surfaces_asphalt` | fresh, sealed, pit, aged (+ `Normal`) | asphalt off the racing surface, painted run-off |

## Models (own work, built from code)

| Model | Group | Triangles (high / low) |
| --- | --- | --- |
| `marshal_post` | `polish_props` | 134 / 38 |
| `distance_board_300`, `_200`, `_100`, `_50` | `polish_props` | 38 / 14 |
| `hoarding` | `polish_props` | 110 / 38 |
| `cone` | `polish_props` | 156 / 66 |
| `tecpro_run` | `polish_props` | 192 / 96 |
| `light_pole` | `polish_structures` | 72 / 30 |
| `start_gantry` | `polish_structures` | 172 / 48 |
| `grandstand` | `polish_structures` | 384 / 84 |

Signs draw with generated textures (`stb_plus.library.GENERATED`: `distance_300`, `distance_200`,
`distance_100`, `distance_50`, `marshal_post`, `hoarding`), named in the catalogue as
`{"generated": name}`; `GENERATED[name].build()` returns the DDS bytes.

`stb_plus.library.build_model(name, low=False)` returns a `Model` (one mesh per catalogue
material, kn5 frame, origin at the foot, front facing -z); the low variant's group ends in
`_lod1`. `to_obj(model)` writes it for viewing in any 3D tool.

Rebuild a pack from its pinned sources with `python scripts/assets/build_library_pack.py assets/library/packs/<name>`.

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

# Scatter pack format

The `scatter` section of a scatter pack's `pack.json` (`assets/packs/tier2_scatter_*`): what is
placed, how densely and where. The loader is `src/stb_plus/scatter/rules.py`; it treats the
section as untrusted and names the first bad field. Shader looks (`looks`) are read by
`scatter/looks.py`.

## Section

| Key | Type | Meaning |
| --- | --- | --- |
| `seed` | whole number, 0 to 2^32 - 1 | Base seed: the same seed and inputs give the same scatter. |
| `chunkM` | number, at least 1 | Centreline length merged into one mesh per kind, metres (a kind may set its own). |
| `tileM` | number, at least 1 | Side of the square tiles candidates are seeded by, metres. |
| `clearanceM` | number, 0 or more | Gap kept from any keep-out surface or wall, metres. |
| `kinds` | list of kinds | One or more, each `kind` name unique. |
| `looks` | list | Per-texture shader settings (`scatter/looks.py`). |

## Kind

| Key | Type | Meaning |
| --- | --- | --- |
| `kind` | text | Name, unique in the pack; also the kn5 group suffix. |
| `shape` | `rock`, `shrub`, `grass` or `model` | Procedural shape, or `model` for the pack's own meshes. |
| `models` | list of names | For `model`: the pack models used as variants (one or more, unique). |
| `variants` | whole number, 1 to 64 | For procedural shapes: how many variants are generated. |
| `texture` | text | Role of the pack texture it draws with. |
| `densityPerHa` | number, 0 to 2000 | Candidates per hectare before the weights below thin them. |
| `edgeM` | [near, far] metres | Distance band from the road edge it stands in. |
| `maxSlopeDeg` | number, 0 to 90 | Steepest ground it stands on. |
| `scale` | [smallest, largest] | Uniform scale range. |
| `radiusM` | number, 0 or more (optional) | Footprint radius at scale 1; a model's own radius counts when larger. |
| `sinkM` | number, 0 or more | How far it is pushed into the ground, metres. |
| `lodOutM` | number, 0 or more | Distance it stops drawing at, metres. |
| `chunkM` | number, at least 1 (optional) | This kind's chunk length; keep it well under `lodOutM`. |
| `classes` | list of codes 0 to 255 | Land-cover codes it grows on; empty means any. |
| `classWeights` | object, code to 0..10 (optional) | Density factor per land-cover class (ESA WorldCover codes, as string keys); a class not listed gets none. |
| `landformWeights` | object, landform to 0..10 (optional) | Density factor where a landform is at full strength, see below. |
| `bands` | true or false (optional) | Placed only inside the document's tree bands. |
| `species` | list, one per model (optional) | Each model's band species; the kind then follows each band's density and mix. |
| `bandGain` | number, 0 to 10 (optional) | Factor on the band's density times its share of this kind's species. |

## landformWeights

Thins or thickens a kind by the shape of the eroded terrain. Keys are among `wash`, `crest`,
`hollow` and `steep`; each value is the density factor where that landform is at full strength.

| Landform | Where it is strong |
| --- | --- |
| `wash` | Beds where the erosion's water gathered. |
| `crest` | Convex ground: ridges, knolls, the tops of banks. |
| `hollow` | Concave ground: dips and the floors of swales. |
| `steep` | Steep eroded slopes. |

At a point each landform has a strength from 0 to 1 (the terrain's working-grid masks,
`terrain/work_masks.py`). A landform's factor runs from 1 at strength 0 to its weight at
strength 1, and the factors of every listed landform multiply, together with the class weight.
For example, grass with `{"wash": 0.15, "hollow": 1.4}` leaves wash beds nearly bare and grows
thicker in dips; rocks with `{"wash": 1.8, "steep": 1.6}` gather in beds and on steep sides.

A kind without `landformWeights`, and any kind on a site without a working grid (no terrain, or
erosion off), places at its plain density. Weights over 1 raise the most a kind can place, so
candidates are drawn at the peak density and thinned; keep them modest. Slope limits stay with
`maxSlopeDeg`.

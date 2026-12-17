# Photoreal within AC1: stock shader recipes

How to get the most realistic look out of vanilla AC1 (no CSP) with the stock shaders in
`profiles/ac1.json`. The values marked **editor** are the ones Sim Track Builder writes into its
own kn5 (read from `contract/fixtures/ac-export/cholla_ridge_ac.zip`), which loaded in AC1 in the
T-22 test; they are the safe baseline. The library's material catalogue
(`assets/library/catalogue.json`) is the source of truth for the numbers each library material
uses, and its check refuses a shader or sampler outside this page.

## AC1's limits that shape the look

- One UV set per vertex, no vertex colours (`profiles/ac1.json`): every blend, wear mark and AO
  term must live in a texture. A shader that wants a "macro + detail" look gets it from two
  textures sampled at the same UV, the detail at `uv * multiplier`.
- Lighting is baked for static geometry only as far as the textures carry it: bake AO (and
  contact shadows) into the diffuse or macro map. Real-time shadows come from the sun only.
- 16-bit indices: at most 65,535 vertices per mesh. Merge small props per kind and chunk.
- Textures are DDS; BC1 for opaque, BC3 for alpha (foliage, fences, decals). Mips always.

## Shader table

| Shader | Samplers | Use for | Notes |
| --- | --- | --- | --- |
| `ksPerPixel` | `txDiffuse` | Simple props, paint, signage | Editor uses it for kerbs, walls and paint. |
| `ksPerPixelAT` | `txDiffuse` (alpha) | Mesh fences, foliage cards, hoarding cut-outs | Alpha test at `ksAlphaRef`; casts cut-out shadows. |
| `ksPerPixelNM` | `txDiffuse`, `txNormal` | Props that need surface relief (concrete blocks, metal) | |
| `ksPerPixelMultiMap_NMDetail` | `txDiffuse`, `txNormal`, `txMaps`, `txDetail`, `txNormalDetail` | Road, run-off, pit lane, concrete aprons | **Editor** run-off and the polished road. Diffuse holds AO and macro colour; detail tiles the scan. |
| `ksMultilayer_fresnel_nm` | `txDiffuse`, `txMask`, `txDetailR/G/B/A`, `txDetailNM` | Terrain (up to four ground layers), the editor's road | Mask RGBA weights the four details; one shared detail normal. |
| `ksTree` | `txDiffuse` (alpha) | Tree billboards and crossed planes | **Editor** trees: ambient 0.35, diffuse 0.2, alpha ref 0.15. Lit softly, no harsh shading. |
| `ksGrass` | `txDiffuse` (alpha) | Grass clumps and tufts | Wind-free in vanilla; keep clumps small and dense. |
| `ksPerPixelAlpha` | `txDiffuse` (alpha) | Glass, decals on top of other surfaces (skid marks, oil) | Alpha blended; draws after opaque, no shadow. |
| `ksPerPixelReflection` | `txDiffuse` | Glass and glossy panels on buildings | Reflects the sky cube. |

## Baseline settings (editor values)

| Setting | Road / run-off | Ground (multilayer) | Props (ksPerPixel) | Metal (armco, fence) | Trees |
| --- | --- | --- | --- | --- | --- |
| `ksAmbient` | 0.6 | 0.6 | 0.6 | 0.6 | 0.35 |
| `ksDiffuse` | 0.6 | 0.6 | 0.6 | 0.6 | 0.2 |
| `ksSpecular` | 0.1 (asphalt), 0 (gravel, sand) | 0 | 0 | 0.3 | 0 |
| `ksSpecularEXP` | 10 | 10 | 10 | 10 | 10 |
| `ksAlphaRef` | 0 | 0 | 0 | 0.5 | 0.15 |

Multilayer extras (editor road / grass): `multR..multA` 0.1 (detail tiling factor),
`magicMult` 1, `fresnelC` 0.1 / 0, `fresnelEXP` 4 / 1, `fresnelMaxLevel` 0.25 / 0,
`tarmacSpecularMultiplier` 0.3 / 0, `detailNMMult` 256 / 1024.

NMDetail extras (editor run-off): `useDetail` 1, `detailUVMultiplier` 20 (the polished road sets
it from the atlas span so the detail repeats every 2 m), `detailNormalBlend` 1.

## Recipes for photoreal surfaces

1. **Two-scale texturing everywhere.** A macro map (diffuse or multilayer `txDiffuse`) at 10 to
   50 cm per texel carries baked AO, damp and dry patches, the racing line and wear; the CC0
   scan tiles on top at its real size (2 to 4 m). This hides tiling and adds the wear AC1 cannot
   paint per vertex.
2. **Keep albedo real.** Scans from Poly Haven are already calibrated; do not brighten them to
   "pop". Fresh asphalt around sRGB 50, aged 100, concrete 150 to 170, white paint 215 to 230,
   grass 70 to 100 green channel. The Tier 1 road levels its detail to the editor's brightness
   because the detail multiplies the diffuse; level a library detail the same way only when it
   replaces an editor texture.
3. **Specular is low on everything natural.** 0 on grass, gravel and sand; 0.05 to 0.1 on
   asphalt (more on a rubbered line through `txMaps`); 0.3 on galvanised steel. High specular
   is the main cause of the plastic look.
4. **Alpha-tested foliage, not blended.** `ksTree` and `ksPerPixelAT` sort correctly and cast
   shadows; `ksPerPixelAlpha` does neither. Bake a darker, bluish tint into the lower half of
   tree cards to fake self-shadowing.
5. **Decals as their own thin meshes.** Skid marks, oil, patch outlines and paint wear go on
   alpha-blended strips 1 to 2 cm above the road, merged per chunk, or straight into the road
   atlas (cheaper, and the polished road already has an atlas).
6. **Normals at half the diffuse size.** Normal maps carry less visible detail; the library
   ships diffuse at 1024 px and normals at 512 px.
7. **CSP is a bonus, never the base.** The CSP overlay (`extension/ext_config.ini`) can add
   Grass FX and RainFX; the vanilla look must stand on its own.

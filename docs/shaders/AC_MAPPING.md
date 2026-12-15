# Track shaders and the AC mapping (T-057)

Formula Libre loads AC1 tracks and draws them with Godot shaders driven by a few of
AC's shader parameters. This tool is Formula Libre's track authoring tool, so it
ships its own track shaders for Formula Libre to adopt, and uses them in its own 3D
preview. Car shaders stay Formula Libre's own.

- **Mapping (engine-free):** `crates/stb-core/src/shading/` reads a `.kn5`
  material and returns the shader to use, its uniform values and its textures.
  The tables are in `shading/table.rs`; this page explains them. Keep the two in step.
- **Shaders:** `godot/shaders/`, one shared body per family
  (`track_lit.gdshaderinc`, `track_multilayer.gdshaderinc`) and a small file per
  alpha mode that sets a define and includes it.

## Picking a shader

| AC shader | Our family |
| --- | --- |
| `ksPerPixel`, `ksPerPixelAT`, `ksPerPixelAlpha`, `ksPerPixelReflection`, `ksPerPixelNM*`, `ksPerPixelMultiMap*`, `ksFlags`, `ksTree`, `ksGrass` | lit |
| `ksMultilayer`, `ksMultilayer_fresnel_nm`, any other `ksMultilayer*` | multilayer |
| anything else | lit (fallback) |

| `.kn5` blend mode and alpha test | Alpha mode | File suffix |
| --- | --- | --- |
| blend mode 1 (alpha blend) | blend | `_blend` |
| alpha tested, or blend mode 2 (alpha to coverage) | cutout at `ksAlphaRef` | `_cutout` |
| otherwise | opaque | none |

So `ksPerPixelAT` with the alpha test on is `res://shaders/track_lit_cutout.gdshader`.

## Uniforms

Every family reads AC's lighting model and fresnel:

| AC property | Uniform | Default when missing |
| --- | --- | --- |
| `ksAmbient` | `ks_ambient` | 0.4 |
| `ksDiffuse` | `ks_diffuse` | 0.4 |
| `ksSpecular` | `ks_specular` | 0 |
| `ksSpecularEXP` | `ks_specular_exp` | 10 |
| `ksAlphaRef` | `ks_alpha_ref` | 0 |
| `fresnelC` | `fresnel_c` | 0 |
| `fresnelEXP` | `fresnel_exp` | 1 |
| `fresnelMaxLevel` | `fresnel_max_level` | 0 |
| `ksEmissive` (vec3, or the scalar on all channels) | `ks_emissive` | black |

The defaults are Mugello's most common values. Lit also reads:

| AC property | Uniform | Default |
| --- | --- | --- |
| `alpha` (`ksPerPixelAlpha`) | `ks_alpha` | 1 |
| `useDetail` (`MultiMap`) | `use_detail` | 0 |
| `detailUVMultiplier` | `detail_uv_multiplier` | 1 |

Multilayer also reads:

| AC property | Uniform | Default |
| --- | --- | --- |
| `multR`, `multG`, `multB`, `multA` | `mult_r` ... `mult_a` (each layer's tiling) | 1 |
| `magicMult` | `magic_mult` (brightness of the layer mix) | 1 |

`use_normal_map` is set to 1 when a lit material binds `txNormal`.

## Textures

| Family | AC sampler | Uniform |
| --- | --- | --- |
| both | `txDiffuse` | `tx_diffuse` |
| lit | `txNormal` | `tx_normal` |
| lit | `txMaps` (R specular, G gloss, B reflection) | `tx_maps` |
| lit | `txDetail` | `tx_detail` |
| multilayer | `txMask` | `tx_mask` |
| multilayer | `txDetailR`, `txDetailG`, `txDetailB`, `txDetailA` | `tx_detail_r` ... `tx_detail_a` |

A sampler that is not bound reads as neutral (white, or a flat normal), so a
material with only `txDiffuse` draws correctly.

## Lighting

The lit family follows AC's per-pixel model (the `tx_maps` and fresnel terms are an approximation of `ksPerPixelMultiMap`; Formula Libre may refine them):

```
colour = albedo * (ambient_light * ks_ambient + sun * ks_diffuse * max(N.L, 0))
       + sun * ks_specular * maps.r * max(N.H, 0) ^ (ks_specular_exp * maps.g)
       + reflection fresnel: min(fresnel_c + (1 - fresnel_c) * (1 - N.V) ^ fresnel_exp, fresnel_max_level)
       + albedo * ks_emissive
albedo = tx_diffuse * (use_detail ? tx_detail(uv * detail_uv_multiplier) : 1)
```

In Godot the ambient factor is `AO` (with `AO_LIGHT_AFFECT = 0`), so the
environment's ambient light is scaled by `ks_ambient` and the sun is not; the sun
terms are in the shader's `light()` function. The fresnel term adds sky
reflection from the environment through Godot's own radiance (it is 0 on every
material this tool exports today).

The multilayer family mixes four tiled layers by the mask's channels:

```
mask   = tx_mask(uv)
detail = (mask.r * tx_detail_r(uv * mult_r) + mask.g * tx_detail_g(uv * mult_g)
        + mask.b * tx_detail_b(uv * mult_b) + mask.a * tx_detail_a(uv * mult_a)) / sum(mask)
albedo = tx_diffuse(uv) * detail * magic_mult
```

then lights it as the lit family does.

## Files

| File | What it is |
| --- | --- |
| `godot/shaders/track_common.gdshaderinc` | Shared uniforms, the fresnel helper and the `light()` function (AC's sun model) |
| `godot/shaders/track_lit.gdshaderinc`, `track_multilayer.gdshaderinc` | Each family's textures and `fragment()` |
| `godot/shaders/track_<family>[_cutout\|_blend].gdshader` | One per family and alpha mode: render modes, an alpha define, then the family include |
| `godot/shaders/track_sky.gdshader` | The environment: a horizon-to-zenith sky, ground below the horizon and a sun disc that follows the first directional light; its colours are uniforms |
| `godot/ui/preview3d/track_materials.gd` | Builds a `ShaderMaterial` from the mapping (through the `TrackShaders` class) and caches materials and textures |

To use them in Formula Libre: copy `godot/shaders/` into the project (the includes
use `res://shaders/` paths), read each `.kn5` material with the mapping above, and
set the uniforms and textures it lists on a `ShaderMaterial` of the chosen file.

## Not mapped yet

Our shaders do not read these; the mapping lists them in `TrackShading::ignored`
so a viewer can report them:

- `txDetailNM`, `detailNMMult` and `tarmacSpecularMultiplier` (multilayer normal detail),
  `txNormalDetail` and `detailNormalBlend` (`ksPerPixelMultiMap_NMDetail`).
- `ksFlags` wave settings (`frequency`, `distortion`): flags draw as static lit meshes.
- `ksGrass` `txVariation`, `scale` and `gain`, and `ksTree` wind settings.
- `MultiMap` car-only settings (`damageZones`, `dirt`, `sunSpecular*`, `isAdditive`,
  `nmObjectSpace`, `shadowBiasMult`).
- Mesh flags such as `transparent` and `cast shadows`, and the material depth mode.

## What this tool exports today

Every material this tool writes is `ksPerPixel`, opaque, with one `txDiffuse`
texture (see `stb-core::scene::material`):

| Surface | `ksAmbient` | `ksDiffuse` | `ksSpecular` | `ksSpecularEXP` | Texture |
| --- | --- | --- | --- | --- | --- |
| Road, pit lane, runoff | 0.6 | 0.6 | 0.1 | 10 | `road.dds` (road and pit lane), `runoff.dds` |
| Grass, gravel, sand | 0.6 | 0.6 | 0 | 10 | `grass.dds`, `gravel.dds`, `sand.dds` |

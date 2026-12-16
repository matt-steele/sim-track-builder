# Track shaders and the AC mapping (T-057, T-165)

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
| `detailNormalBlend` (`NMDetail`) | `detail_normal_blend` | 0 |

Multilayer also reads:

| AC property | Uniform | Default |
| --- | --- | --- |
| `multR`, `multG`, `multB`, `multA` | `mult_r` ... `mult_a` (each layer's repeats per metre of world X and Z) | 1 |
| `magicMult` | `magic_mult` (brightness of the layer mix) | 1 |
| `detailNMMult` (`_fresnel_nm`) | `detail_nm_mult` (detail normal map repeats per mesh UV unit) | 0 |
| `tarmacSpecularMultiplier` (`_fresnel_nm`) | `tarmac_specular_multiplier` | 1 |

Three switches are set from the material, each 1 or 0:

| Uniform | Set when |
| --- | --- |
| `use_normal_map` | a lit material binds `txNormal` |
| `use_detail_normal_map` | a lit material binds `txNormalDetail`, or a multilayer one `txDetailNM` |
| `use_fresnel_specular` | the AC shader name contains `_fresnel` (`ksMultilayer_fresnel_nm`) |

## Textures

| Family | AC sampler | Uniform |
| --- | --- | --- |
| both | `txDiffuse` | `tx_diffuse` |
| lit | `txNormal` | `tx_normal` |
| lit | `txMaps` (R specular, G gloss, B reflection) | `tx_maps` |
| lit | `txDetail` | `tx_detail` |
| multilayer | `txMask` | `tx_mask` |
| lit | `txNormalDetail` (`NMDetail`) | `tx_normal_detail` |
| multilayer | `txDetailR`, `txDetailG`, `txDetailB`, `txDetailA` | `tx_detail_r` ... `tx_detail_a` |
| multilayer | `txDetailNM` (`_fresnel_nm`) | `tx_detail_nm` |

A sampler that is not bound reads as neutral (white, or a flat normal), so a
material with only `txDiffuse` draws correctly.

## Lighting

The lit family follows AC's per-pixel model (the `tx_maps` and fresnel terms are an approximation of `ksPerPixelMultiMap`; Formula Libre may refine them):

```
colour = albedo * (ambient_light * ks_ambient + sun * ks_diffuse * max(N.L, 0))
       + sun * ks_specular * maps.r * max(N.H, 0) ^ (ks_specular_exp * maps.g)
       + reflection fresnel: min(fresnel_c + (1 - fresnel_c) * (1 - N.V) ^ fresnel_exp, fresnel_max_level)
       + albedo * ks_emissive
detail_weight = use_detail * (1 - tx_diffuse.a)
albedo = mix(tx_diffuse, tx_diffuse * tx_detail(uv * detail_uv_multiplier), detail_weight)
normal = mix(tx_normal(uv), tx_normal_detail(uv * detail_uv_multiplier),
             detail_normal_blend * detail_weight)
```

The diffuse alpha is the detail mask, as in AC's `MultiMap` shaders: alpha 1 shows
the diffuse alone, alpha 0 the full detail and detail normal map.

In Godot the ambient factor is `AO` (with `AO_LIGHT_AFFECT = 0`), so the
environment's ambient light is scaled by `ks_ambient` and the sun is not; the sun
terms are in the shader's `light()` function. The fresnel term adds sky
reflection from the environment through Godot's own radiance (it is 0 on every
material this tool exports today).

The multilayer family mixes four tiled layers by the mask's channels:

```
xz       = world position X and Z, metres
mask     = tx_mask(uv)
combined = mask.r * tx_detail_r(xz * mult_r) + mask.g * tx_detail_g(xz * mult_g)
         + mask.b * tx_detail_b(xz * mult_b) + mask.a * tx_detail_a(xz * mult_a)
colour   = tx_diffuse(uv) * combined * magic_mult          (RGB and alpha)
normal   = tx_detail_nm(uv * detail_nm_mult)                (when bound)
highlight strength = colour.a * (use_fresnel_specular
    ? clamp(min(tarmac_specular_multiplier * (1 - N.V) ^ fresnel_exp + fresnel_c, fresnel_max_level))
    : ks_specular)
```

then lights it as the lit family does. This follows AC's own shaders as recreated
by Custom Shaders Patch (`recreated/ksMultilayer_ps.fx` and
`ksMultilayer_fresnel_nm_ps.fx` in its public `acc-shaders` repository): the detail
layers tile in **world space**, not along the mesh UV, so `multR` is repeats per
metre (Mugello's road uses 2 for paint and 0.8 for tarmac); the mask weights are
not normalised, so a mask whose channels sum to less than 1 darkens; and the
colour's alpha scales the highlight. Before T-165 our shader tiled the layers by
UV and normalised the mask, which drew Mugello's multilayer surfaces wrongly.

## Files

| File | What it is |
| --- | --- |
| `godot/shaders/track_common.gdshaderinc` | Shared uniforms, the fresnel helper and the `light()` function (AC's sun model) |
| `godot/shaders/track_lit.gdshaderinc`, `track_multilayer.gdshaderinc` | Each family's textures and `fragment()` |
| `godot/shaders/track_<family>[_cutout\|_blend].gdshader` | One per family and alpha mode: render modes, an alpha define, then the family include |
| `godot/shaders/track_sky.gdshader` | The environment: a horizon-to-zenith sky, ground below the horizon, procedural clouds with a coverage control and a sun disc that follows the first directional light; its colours and cover are uniforms, set from the core's light rig (`stb-core::sky::light_rig`, applied by `ui/preview3d/sky_rig.gd`) |
| `godot/ui/preview3d/track_materials.gd` | Builds a `ShaderMaterial` from the mapping (through the `TrackShaders` class) and caches materials and textures |

To use them in Formula Libre: copy `godot/shaders/` into the project (the includes
use `res://shaders/` paths), read each `.kn5` material with the mapping above, and
set the uniforms and textures it lists on a `ShaderMaterial` of the chosen file.

## Not mapped yet

Our shaders do not read these; the mapping lists them in `TrackShading::ignored`
so a viewer can report them:

- `ksFlags` wave settings (`frequency`, `distortion`): flags draw as static lit meshes.
- `ksGrass` `txVariation`, `scale` and `gain`, and `ksTree` wind settings.
- `MultiMap` car-only settings (`damageZones`, `dirt`, `sunSpecular*`, `isAdditive`,
  `nmObjectSpace`, `shadowBiasMult`).
- Mesh flags such as `transparent` and `cast shadows`, and the material depth mode.

## What this tool exports today

Stock AC shaders only (see `stb-core::scene::material` and its `recipes` module).
Sampler names and slots copy Mugello's own materials.

| Surface | Shader | Textures (slot) |
| --- | --- | --- |
| Road, pit lane | `ksMultilayer_fresnel_nm` | `txDiffuse` `road_macro.dds` (0), `txMask` `road_mask.dds` (1), `txDetailR`..`A` `road.dds` (2 to 5), `txDetailNM` `road_nm.dds` (21) |
| Land, grass bands, grass areas | `ksMultilayer_fresnel_nm` | `land_macro.dds`, `land_mask.dds`, `grass.dds` in R to A, `txDetailNM` `grass_nm.dds` (21) |
| Runoff, gravel, sand | `ksPerPixelMultiMap_NMDetail` | `txDiffuse` its own (alpha 128 shows half grain), `txNormal` `area_flat_nm.dds`, `txMaps` `area_maps.dds`, `txDetail` `area_grain.dds`, `txNormalDetail` `area_grain_nm.dds` |
| Kerb | `ksPerPixel` | `txDiffuse` `kerb.dds` |

- **Detail layers tile in world space.** `multR`..`multA` are repeats per metre
  (1 / the scene's road or grass tile), as AC samples them at world X and Z.
- **The mesh UV places the macro image.** Road and pit lane share a 1,024 m square
  atlas: the lap, then the pit lane, cut into pieces one column each, so every
  metre of road has its own macro pixels, measured from the export's start line. Grass lies
  under one 4,096 m square centred on the road. `detailNMMult` is therefore a
  constant: 256 for the road, 1,024 for grass (one detail normal repeat per 4 m).
- **Highlights.** The road uses `fresnelC` 0.1, `fresnelEXP` 4, `fresnelMaxLevel`
  0.25 and `tarmacSpecularMultiplier` 0.3; grass has none. `magicMult` is 1.
- **Road wear (T-175).** The road macro is white except for a rubber band painted
  over the AI line (`fast_lane.ai`), darker where the line corners and brakes hard
  (`stb-core::wear`). It is made at four times the export's texture side (2,048 px,
  half a metre a texel, by default). The land macro is still white, and masks pick
  layer R only.
- **Formats.** BC3 where alpha means something (area diffuses, road macro, masks),
  BC1 for colour and normal maps, the kerb uncompressed. Plain fills are one 4 px block.
- **Unverified in AC.** The detail normal maps' Y direction and the look of the
  fresnel values; both are on the supervised AC check (T-166).

## Sky and light (T-SKY)

The sun, sky, ambient light, haze and tone come from `stb-core::sky::light_rig`, not from
constants in the shaders, so Formula Libre can apply the same numbers:

- **Sun:** direction from the track's latitude, longitude, date and time; colour reddened by the
  air mass; strength and shadow darkness fade with cloud cover. Shadows come from the engine's
  directional light, and `light()` gets them through `ATTENUATION`.
- **Overcast** is its own model, not a dimmer sun: past about 55% cover the direct sun and its
  shadows fade to 8%, the grey sky lights the scene evenly (ambient from the sky, a little
  brighter), haze thickens, and contrast and saturation drop. The global shader parameter
  `sky_overcast` (0 to 1) makes `light()` widen and weaken the asphalt's sun highlight.
- **Ambient light** is taken from the sky shader, scaled by `ks_ambient` per material as before.
- **Haze** is exponential fog in the horizon colour; **tone** is the filmic mapper with the rig's
  exposure, contrast and saturation.

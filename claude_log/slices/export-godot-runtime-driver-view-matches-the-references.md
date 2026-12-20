# Export: Godot runtime driver view matches the references (STBG-23)

**Done when:** 144 fps (1% low at least 100) on the driver's camera benchmark at 5120x1440 on the RTX 5070, no visible vegetation pop-in, and lighting, sky, anti-aliasing and noise visibly closer to Matt's two reference images

**Status:** merged (PRs #555, #558; one commit per step). Measured on the RTX 5070 at 5120x1440, env-1 Temperate v021 with its legacy look keys removed: before 202 fps average, 130 1% low, after 209 average, 144 1% low (GPU p99 5.5 ms).

## What exists now

- **Benchmark:** `scripts/windows/bench-viewer.ps1 -Package <x.stbg> -Out <dir>` runs `godot/addons/stbg_viewer/drive_bench.gd`: viewer render settings, warm-up, the four `line_NN` bookmark pictures, then a 50 m/s drive of the racing line with vsync off, written to `bench.json`. Maths in `drive_path.gd`. The old reviewer harness stepped the camera from sample to sample (about 15 moves a second), which looked like 10 fps.
- **Noise:** runtime textures now load with mipmaps (`EngineAdapter.load_texture`); every sampler already asked for mipmap filtering, so far texels aliased. `adapter/render_quality.gd` gives the viewer TAA, 16x anisotropic filtering and a 4096 shadow map.
- **Frame time:** the foliage shader's alpha-to-coverage edge pushed all leaf cards into the transparent pass; removed. The sky's scattering runs at quarter resolution with no TIME use. `--gpu-profile` on the viewer prints the pass costs.
- **Look:** `loader/atmosphere.gd` (constants, sun transmittance, white balance) feeds `adapter/atmosphere_sky.gdshader` and `adapter/atmosphere_look.gd` (sky, sky ambient, aerial-perspective fog from `visibility_km`, four blended shadow cascades to 250 m). Post keys: `sky_model` (`atmosphere` default, `gradient` legacy), `turbidity`, `sun_strength`, `visibility_km`, `altitude_m`, `sky_cloud_cover`. The ground shader's painted horizon is off under it.
- **Pop-in:** multimesh levels dither-fade over 15% of each switch distance; `instance_cull_m` is held to at least 600 m (`InstanceFeature.far_cull`). The viewer warm-up now views the whole package from eight points before the drive.
- **Vegetation (step 4):** env-1 now grows blade grass: `stb_plus.scatter.grass_maps` counts the pack's grass clump models as grass and keeps blades off keep-out surfaces; `loader/grass_tiers.gd` plans two tiers of blade patches (near to 32 m, mid to 90 m, 0.22 m tallest) with a mixed hash, `adapter/grass_adapter.gd` builds patch meshes whose UV is each blade's root. The temperate pack's tree cards are broadleaf scans scaled 1.9-2.7. Foliage cards fade when edge-on and their top planes only from above. The ground's specular is 0.12 (`specular_value`), detail materials take a params `tint`, and the sky draws glare round the sun with additive bloom (`sun_bloom`, `sun_bloom_threshold`).
- **Sun and grass (steps 6 and 7):** the sky hides the sun's disc inside a clipped warm glare core and aureole, bloom is wider with a linear upscale, and tarmac turns glossy at grazing views. Grass is now a camera-following turf field (`loader/grass_field.gd`, `adapter/grass_field_node.gd`, `adapter/grass.gdshader`): fine single-triangle blades in a near and a mid ring of chunks, kept, sized and stood on the terrain by the shader from two packed maps, at least 0.9 px wide, with a few small flowers. `loader/grass_tiers.gd` is gone. Bench 144 / 105 at 5120x1440 (step 5 measured 139 / 104 the same day).
- **Materials:** detail shader draws unpainted asphalt neutral grey (desaturate, gain, specular 0.4); foliage shader leans normals up (`normal_up_bias`) and takes `leaf_gain` and `leaf_greening`; decals clamp their texture.

## Follow-ups

- Env presets should drop the legacy look keys (`exposure_ev` -1.1, `sun_energy`, `ambient_energy`, sky colours, `shadow_distance_m` 80) and set `leaf_gain` 1.5 and `leaf_greening` 0.5 on tree materials; the tree and asphalt library textures themselves are dark olive and pink-brown and should be fixed in the Blender ground truth.
- Env-1 preset values used for the step 4 shots: ground `tint` [0.66, 0.8, 0.5], `scatter_grass` `leaf_gain` 1.9 and `leaf_greening` 0.3, post `saturation` 1.15.
- Env-1 still loads in about 3 s with the grass field (the old tiers took about 5 s more); profile what remains.
- A few dark specks remain in the sky over far tree lines; the broadleaf scans are small, so a per-model size in the card recipe would replace the rule scale.
- Unit-run leaks in test_lighting_feature and test_instance_feature exist on overnight/common too.

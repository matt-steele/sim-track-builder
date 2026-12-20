// Terrain shader for the .stbg runtime (env-2 Desert): world-space triplanar ground texture
// with no repeating tiles (a near and a far scale blended by distance), rock strata on steep
// ground, and a soft fade to the haze colour at the horizon. No UVs or tangents needed.
shader_type spatial;
render_mode cull_back, diffuse_burley, specular_schlick_ggx;

// Ground texture (the manifest's albedo for the class) and its tint.
uniform sampler2D albedo_tex : source_color, hint_default_white, filter_linear_mipmap_anisotropic, repeat_enable;
uniform vec4 tint : source_color = vec4(1.0);
// Metres one texture tile covers near the camera, and for the far (de-tiling) scale.
uniform float tile_m = 6.0;
uniform float far_tile_m = 53.0;
// Distance in metres over which the near scale gives way to the far scale.
uniform float detail_fade_start_m = 30.0;
uniform float detail_fade_end_m = 160.0;
// Rock on steep ground: slope (1 - normal.y) where it starts and is complete.
uniform float rock_slope_start = 0.22;
uniform float rock_slope_end = 0.5;
// Strata: vertical period of one band in metres, how strongly bands tint, and the two rock colours.
uniform float strata_period_m = 1.8;
uniform float strata_strength = 0.6;
uniform vec4 rock_colour_a : source_color = vec4(0.55, 0.36, 0.24, 1.0);
uniform vec4 rock_colour_b : source_color = vec4(0.72, 0.52, 0.36, 1.0);
// Large-scale colour variation across the ground, in metres per cycle and strength.
uniform float macro_scale_m = 140.0;
uniform float macro_strength = 0.25;
// Horizon fade: distance range and colour it blends toward, and how much at most.
uniform float horizon_start_m = 200.0;
uniform float horizon_end_m = 1200.0;
uniform vec4 horizon_colour : source_color = vec4(0.78, 0.66, 0.52, 1.0);
uniform float horizon_strength = 0.5;
uniform float roughness_value = 0.92;
// Dielectric reflectance of the ground. Ground cover scatters light inside its leaves and soil
// crumbs, so it reflects little at the surface; a higher value turned the ground pale and
// yellow at a grazing view toward a low sun.
uniform float specular_value : hint_range(0.0, 1.0) = 0.12;
// Waterline sand band: ground within `shore_band_m` above `water_level_m` blends to wet sand and
// below it to darker wet ground. The level defaults far below any ground, which turns it off.
uniform float water_level_m = -100000.0;
uniform float shore_band_m = 1.6;
uniform vec4 shore_colour : source_color = vec4(0.78, 0.7, 0.52, 1.0);
uniform vec4 wet_colour : source_color = vec4(0.32, 0.27, 0.2, 1.0);

// Fine ground grain (0 leaves the ground as it was): the colour is pulled to `grain_hue` at the
// same brightness and given grain at three clump scales from `grain_cell_m`, plus mottling at
// patch scale. Each scale fades out where it would be finer than a pixel, so the ground reads as a
// dense carpet (turf, gravel) at every distance without shimmer.
uniform float grain_strength : hint_range(0.0, 1.0) = 0.0;
uniform vec4 grain_hue : source_color = vec4(0.25, 0.36, 0.15, 1.0);
uniform float grain_hue_mix : hint_range(0.0, 1.0) = 0.6;
// Brightness of grained ground against the plain ground (turf under blades reads deeper).
uniform float grain_value = 0.72;
uniform float grain_cell_m = 0.012;
uniform float grain_contrast = 0.7;
uniform float patch_m = 0.8;
uniform float patch_contrast = 0.45;

varying vec3 world_pos;
varying vec3 world_normal;

// Cheap hash and value noise: no texture reads, so the shader stays bandwidth-light.
float hash21(vec2 p) {
	p = fract(p * vec2(123.34, 456.21));
	p += dot(p, p + 45.32);
	return fract(p.x * p.y);
}

float value_noise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	vec2 u = f * f * (3.0 - 2.0 * f);
	return mix(mix(hash21(i), hash21(i + vec2(1.0, 0.0)), u.x),
			mix(hash21(i + vec2(0.0, 1.0)), hash21(i + vec2(1.0, 1.0)), u.x), u.y);
}

// Signed noise at cells of `cell_m`, faded to 0 where a cell is under a pixel.
float grain_octave(vec2 xz, float cell_m) {
	vec2 p = xz / cell_m;
	return (value_noise(p) - 0.5) * (1.0 - smoothstep(0.35, 1.2, length(fwidth(p))));
}

// `colour` with the fine grain: hue pulled to `grain_hue` at the same brightness, grain at
// three clump scales and mottling at two patch scales.
vec3 with_grain(vec3 colour, vec2 xz) {
	const vec3 LUMA = vec3(0.2126, 0.7152, 0.0722);
	vec3 hue = grain_hue.rgb * (dot(colour, LUMA) / max(dot(grain_hue.rgb, LUMA), 0.0001));
	vec3 hued = mix(colour, hue, grain_hue_mix * grain_strength) * mix(1.0, grain_value, grain_strength);
	float grain = grain_octave(xz, grain_cell_m) * 0.5 + grain_octave(xz, grain_cell_m * 4.0) * 0.3 + grain_octave(xz, grain_cell_m * 16.0) * 0.2;
	float mottle = grain_octave(xz, patch_m) * 0.6 + grain_octave(xz, patch_m * 4.0) * 0.4;
	return hued * (1.0 + (grain * grain_contrast + mottle * patch_contrast) * 2.0 * grain_strength);
}

// Domain warp strength (in tiles) and the rotation per scale that break up a visible tiling grid.
const float WARP_TILES = 0.35;
const float WARP_SCALE = 0.37;
// Repeat breaker: noise period in near tiles (not a whole number) and its brightness swing.
const float REPEAT_BREAK_TILES = 2.3;
const float REPEAT_BREAK_STRENGTH = 0.3;

// Triplanar sample of the ground texture at a tile size, blended by the normal. The texture
// coordinates are rotated by `angle` and warped by low-frequency noise so no grid shows from altitude.
vec3 triplanar(vec3 p, vec3 n, float size_m, float angle, float warp_tiles) {
	vec3 w = pow(abs(n), vec3(4.0));
	w /= (w.x + w.y + w.z + 0.0001);
	mat2 rot = mat2(vec2(cos(angle), sin(angle)), vec2(-sin(angle), cos(angle)));
	// The warp noise is skipped when a scale asks for none (the far scale, where it is invisible).
	vec2 off = vec2(0.0);
	if (warp_tiles > 0.0) {
		vec2 warp = vec2(value_noise(p.xz * WARP_SCALE / size_m), value_noise(p.xz * WARP_SCALE / size_m + 17.3)) - 0.5;
		off = warp * warp_tiles * 2.0;
	}
	vec3 x = texture(albedo_tex, rot * (p.zy / size_m) + off).rgb;
	vec3 y = texture(albedo_tex, rot * (p.xz / size_m) + off).rgb;
	vec3 z = texture(albedo_tex, rot * (p.xy / size_m) + off).rgb;
	return x * w.x + y * w.y + z * w.z;
}

void vertex() {
	world_pos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	world_normal = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}

void fragment() {
	vec3 n = normalize(world_normal);
	float dist = length(world_pos - CAMERA_POSITION_WORLD);
	// Ground colour: near and far tile scales hide the repeat; the far one takes over with distance.
	float far_mix = smoothstep(detail_fade_start_m, detail_fade_end_m, dist);
	// Each triplanar is three texture reads, so only the scales that show are sampled (distance is smooth,
	// so neighbouring pixels branch together).
	vec3 near_col = far_mix < 1.0 ? triplanar(world_pos, n, tile_m, 0.0, WARP_TILES) : vec3(0.0);
	vec3 far_col = far_mix > 0.0 ? triplanar(world_pos, n, far_tile_m, 0.9, 0.0) : vec3(0.0);
	vec3 ground = mix(near_col, far_col, far_mix) * tint.rgb;
	// Brightness drift at a scale unrelated to the tile, so the near tile's repeat does not read as stamps.
	if (far_mix < 1.0) {
		ground *= 1.0 + (value_noise(world_pos.xz / (tile_m * REPEAT_BREAK_TILES)) - 0.5) * REPEAT_BREAK_STRENGTH;
	}
	// Large patches of lighter and darker ground break up the whole.
	float macro = value_noise(world_pos.xz / macro_scale_m) * 0.65 + value_noise(world_pos.xz / (macro_scale_m * 0.31)) * 0.35;
	ground *= 1.0 + (macro - 0.5) * 2.0 * macro_strength;
	// Fine grain (turf, gravel) where the material asks for it.
	if (grain_strength > 0.0) {
		ground = with_grain(ground, world_pos.xz);
	}
	// Rock strata on steep ground: bands in height, warped by noise so they are not ruler-straight.
	float slope = 1.0 - n.y;
	float rock = smoothstep(rock_slope_start, rock_slope_end, slope + (value_noise(world_pos.xz / 9.0) - 0.5) * 0.12);
	// Strata detail (banding and fine grain) only where rock shows and the ground is near enough to see it;
	// far rock takes the mean colour, which saves four noise calls per pixel over most of the aerial view.
	vec3 rock_col = mix(rock_colour_a.rgb, rock_colour_b.rgb, 0.5);
	if (rock > 0.001 && far_mix < 1.0) {
		float warp = (value_noise(world_pos.xz / 23.0) - 0.5) * 2.0 * strata_period_m;
		float band = value_noise(vec2((world_pos.y + warp) / strata_period_m, 0.5 + floor(world_pos.y / (strata_period_m * 4.0))));
		float fine = value_noise(world_pos.xz * 1.7 + world_pos.y * 3.1);
		rock_col = mix(rock_colour_a.rgb, rock_colour_b.rgb, band) * mix(1.0, 0.8 + 0.4 * fine, strata_strength);
	}
	vec3 col = mix(ground, rock_col, rock);
	// Waterline: sand just above the water, wet dark ground at and below it.
	float above = world_pos.y - water_level_m;
	float shore = 1.0 - smoothstep(0.0, shore_band_m, above);
	col = mix(col, shore_colour.rgb, shore * step(-0.0001, above) * 0.85);
	col = mix(col, wet_colour.rgb, 1.0 - smoothstep(-0.4, 0.0, above));
	// Fade toward the haze colour at the horizon so far ground meets the sky without a seam.
	col = mix(col, horizon_colour.rgb, smoothstep(horizon_start_m, horizon_end_m, dist) * horizon_strength);
	ALBEDO = col;
	ROUGHNESS = roughness_value;
	SPECULAR = specular_value;
}

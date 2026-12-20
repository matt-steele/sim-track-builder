// Terrain shader for the .stbg runtime: world-space triplanar ground texture with no repeating
// tiles (a near and a far scale blended by distance), rock strata on steep ground, procedural
// relief that bends the normal (bumps, gullies, strata ledges), scrub speckle for far hills, and
// a soft fade to the haze colour at the horizon. No UVs or tangents needed.
shader_type spatial;
render_mode cull_back, diffuse_burley, specular_schlick_ggx;

#include "res://addons/stbg_runtime/adapter/terrain_relief.gdshaderinc"

// Ground texture (the manifest's albedo for the class) and its tint.
uniform sampler2D albedo_tex : source_color, hint_default_white, filter_linear_mipmap_anisotropic, repeat_enable;
uniform vec4 tint : source_color = vec4(1.0);
// Whole-ground colour map over the mesh's own UVs (the macro colour the Blender stage paints for the
// terrain), used when `use_macro` is 1. Then `albedo_tex` is the tiled detail texture and only its
// variation about its own mean shows, so the macro sets the colour and no tile repeats the map.
uniform sampler2D macro_tex : source_color, hint_default_white, filter_linear_mipmap, repeat_disable;
uniform float use_macro = 0.0;
// How strongly the tiled detail's variation shows over the macro colour.
uniform float detail_strength : hint_range(0.0, 2.0) = 1.0;
// Metres one texture tile covers near the camera, and for the far (de-tiling) scale.
uniform float tile_m = 6.0;
uniform float far_tile_m = 53.0;
// Distance in metres over which the near scale gives way to the far scale.
uniform float detail_fade_start_m = 30.0;
uniform float detail_fade_end_m = 160.0;
// Rock on steep ground: slope (1 - normal.y) where it starts and is complete.
uniform float rock_slope_start = 0.22;
uniform float rock_slope_end = 0.5;
// How much noise moves the rock edge (in slope units), and the noise cell in metres: more breakup
// brings rock outcrops onto moderate slopes and grounds them into soil on steep ones.
uniform float rock_breakup = 0.12;
uniform float rock_breakup_m = 9.0;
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

// Tile repeat breaker: 1 samples each tile twice at noise-picked offsets so no repeat shows from
// altitude (one more texture read per plane); 0 keeps the single read.
uniform float untile = 0.0;
// Relief (0 leaves the normal as it was): how far the procedural bumps lean the normal, the finest
// bump cell in metres (three coarser octaves at 4x steps), the share of downhill gullies on slopes,
// and how much the relief darkens hollows and lightens crests in the colour.
uniform float relief_strength : hint_range(0.0, 2.0) = 0.0;
uniform float relief_cell_m = 0.5;
uniform float relief_gully : hint_range(0.0, 2.0) = 0.6;
uniform float relief_shade : hint_range(0.0, 1.0) = 0.25;
// Strata ledges on rock (0 off): how far the ledges lean the normal. Bands show at the strata
// period and two coarser periods, so far cliffs keep their layering.
uniform float strata_relief : hint_range(0.0, 3.0) = 0.0;
// Scrub speckle for far hills (0 off): share of cells with a dark plant dot, cell size in metres,
// the dot colour, and the distance over which the dots fade in (where scattered plants thin out).
uniform float speckle_density : hint_range(0.0, 1.0) = 0.0;
uniform float speckle_cell_m = 4.0;
uniform vec4 speckle_colour : source_color = vec4(0.22, 0.2, 0.12, 1.0);
uniform float speckle_start_m = 40.0;
uniform float speckle_full_m = 90.0;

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

// Unit gradient at lattice corner `c`, from its hash.
vec2 corner_gradient(vec2 c) {
	float angle = hash21(c) * 6.2831853;
	return vec2(cos(angle), sin(angle));
}

// Gradient noise about 0.5 (roughly 0.15 to 0.85). Unlike value noise it has no flat plateaus at the
// lattice corners, so its contours wander instead of running along the cell grid: thresholded at
// hill scale, value noise leaves long straight edges that read as diagonals in perspective.
float gradient_noise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	// Quintic fade: continuous slope and curvature across cell edges, so no creases show either.
	vec2 u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
	float a = dot(corner_gradient(i), f);
	float b = dot(corner_gradient(i + vec2(1.0, 0.0)), f - vec2(1.0, 0.0));
	float c = dot(corner_gradient(i + vec2(0.0, 1.0)), f - vec2(0.0, 1.0));
	float d = dot(corner_gradient(i + vec2(1.0, 1.0)), f - vec2(1.0, 1.0));
	return 0.5 + mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

// Large-scale breakup noise in about [0, 1]: three octaves of gradient noise, each turned by
// BREAKUP_ROTATION and BREAKUP_LACUNARITY finer, over a domain warp of BREAKUP_WARP cells, so no
// lattice direction survives in the pattern. Used where a threshold turns noise into an edge.
const mat2 BREAKUP_ROTATION = mat2(vec2(0.8, 0.6), vec2(-0.6, 0.8));
const float BREAKUP_LACUNARITY = 2.17;
const float BREAKUP_WARP = 0.6;
const vec3 BREAKUP_WEIGHTS = vec3(0.6, 0.27, 0.13);
float breakup_noise(vec2 xz, float cell_m) {
	vec2 p = xz / cell_m;
	vec2 warp = vec2(gradient_noise(p * 0.5 + 3.1), gradient_noise(p * 0.5 + 11.7)) - 0.5;
	p += warp * 2.0 * BREAKUP_WARP;
	float n = gradient_noise(p) * BREAKUP_WEIGHTS.x;
	p = BREAKUP_ROTATION * p * BREAKUP_LACUNARITY;
	n += gradient_noise(p) * BREAKUP_WEIGHTS.y;
	p = BREAKUP_ROTATION * p * BREAKUP_LACUNARITY;
	n += gradient_noise(p) * BREAKUP_WEIGHTS.z;
	// Stretch about the mean so the spread matches the value noise this replaced.
	return clamp(0.5 + (n - 0.5) * 1.4, 0.0, 1.0);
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

// Mip level that is one texel for any detail texture (its mean colour), and the least mean used, so
// a near-black detail cannot blow the macro colour up.
const float DETAIL_MEAN_LOD = 16.0;
const float DETAIL_MEAN_FLOOR = 0.02;

// Triplanar planes under this weight are not sampled.
const float PLANE_MIN_WEIGHT = 0.02;

// One read of the ground texture at `uv`, with the repeat breaker when it is on.
vec3 plane_sample(vec2 uv) {
	return untile > 0.5 ? untiled_sample(albedo_tex, uv) : texture(albedo_tex, uv).rgb;
}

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
	// Planes with a negligible weight are skipped: on open ground only the top plane is read.
	vec3 sum = vec3(0.0);
	float total = 0.0;
	if (w.x > PLANE_MIN_WEIGHT) { sum += plane_sample(rot * (p.zy / size_m) + off) * w.x; total += w.x; }
	if (w.y > PLANE_MIN_WEIGHT) { sum += plane_sample(rot * (p.xz / size_m) + off) * w.y; total += w.y; }
	if (w.z > PLANE_MIN_WEIGHT) { sum += plane_sample(rot * (p.xy / size_m) + off) * w.z; total += w.z; }
	return sum / max(total, 0.0001);
}

// Strata band periods: the base period and two coarser ones (in base periods), and each one's weight
// in the band colour. Coarse bands carry the layering on far cliffs once fine ones are sub-pixel.
const float STRATA_COARSE_1 = 4.0;
const float STRATA_COARSE_2 = 14.0;
const vec3 STRATA_WEIGHTS = vec3(0.5, 0.3, 0.2);
// Rock strata at `p`: returns (band colour mix in [0, 1], world gradient of the ledge relief).
// `footprint` is the pixel size in metres; bands finer than a pixel fade to their mean.
vec4 rock_strata(vec3 p, float footprint) {
	// Beds settle under gravity, so bands follow world height alone: level on every face and slope.
	float y = p.y;
	vec3 dy = vec3(0.0, 1.0, 0.0);
	vec3 periods = strata_period_m * vec3(1.0, STRATA_COARSE_1, STRATA_COARSE_2);
	float band = 0.5;
	vec3 grad = vec3(0.0);
	for (int k = 0; k < 3; k++) {
		float fade = relief_octave_fade(footprint, periods[k] * 0.5);
		if (fade <= 0.0) {
			continue;
		}
		float t = y / periods[k];
		// Colour: each layer its own shade, smooth across layer boundaries.
		band += (value_noise(vec2(t, 0.5 + float(k) * 9.1)) - 0.5) * 2.0 * STRATA_WEIGHTS[k] * fade;
		grad += strata_ledge(t, dy / periods[k], periods[k]).yzw * fade;
	}
	return vec4(clamp(band, 0.0, 1.0), grad);
}

// The second scrub layer: its cell against the first, and its rotation (about 37 degrees).
const float SPECKLE_LAYER_SCALE = 1.43;
const mat2 SPECKLE_ROTATION = mat2(vec2(0.8, 0.6), vec2(-0.6, 0.8));

// Relief shading: the height (in finest cells) at which hollows and crests take the full shade. The
// averaged relief height is dominated by its coarsest octaves, so this is a few coarse cells' worth.
const float RELIEF_SHADE_RANGE = 8.0;

// Ground relief at `p` with normal `n`: bumps on the top plane, bumps and downhill gullies on the
// side planes, blended like the triplanar texture. Returns (height in metres, world gradient).
vec4 ground_relief(vec3 p, vec3 n, float footprint) {
	vec3 w = pow(abs(n), vec3(3.0));
	w /= (w.x + w.y + w.z + 0.0001);
	vec4 sum = vec4(0.0);
	if (w.y > PLANE_MIN_WEIGHT) {
		vec3 r = relief_plane(p.xz, relief_cell_m, footprint, 0.0);
		sum += vec4(r.x, r.y, 0.0, r.z) * w.y;
	}
	if (w.x > PLANE_MIN_WEIGHT) {
		vec3 r = relief_plane(p.zy, relief_cell_m, footprint, relief_gully);
		sum += vec4(r.x, 0.0, r.z, r.y) * w.x;
	}
	if (w.z > PLANE_MIN_WEIGHT) {
		vec3 r = relief_plane(p.xy, relief_cell_m, footprint, relief_gully);
		sum += vec4(r.x, r.y, r.z, 0.0) * w.z;
	}
	return sum;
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
	vec3 ground = mix(near_col, far_col, far_mix);
	if (use_macro > 0.5) {
		// The detail's mean colour is its smallest mip; dividing by it keeps the macro's colour.
		vec3 mean = max(textureLod(albedo_tex, vec2(0.5), DETAIL_MEAN_LOD).rgb, vec3(DETAIL_MEAN_FLOOR));
		ground = texture(macro_tex, UV).rgb * mix(vec3(1.0), ground / mean, detail_strength);
	}
	ground *= tint.rgb;
	// Brightness drift at a scale unrelated to the tile, so the near tile's repeat does not read as stamps.
	if (far_mix < 1.0) {
		ground *= 1.0 + (value_noise(world_pos.xz / (tile_m * REPEAT_BREAK_TILES)) - 0.5) * REPEAT_BREAK_STRENGTH;
	}
	// Large patches of lighter and darker ground break up the whole.
	float macro = gradient_noise(world_pos.xz / macro_scale_m) * 0.65 + gradient_noise(BREAKUP_ROTATION * world_pos.xz / (macro_scale_m * 0.31)) * 0.35;
	ground *= 1.0 + (macro - 0.5) * 2.0 * macro_strength;
	// Fine grain (turf, gravel) where the material asks for it.
	if (grain_strength > 0.0) {
		ground = with_grain(ground, world_pos.xz);
	}
	// Rock strata on steep ground: bands in height, warped by noise so they are not ruler-straight.
	float slope = 1.0 - n.y;
	// The noise moves the edge by at most `rock_breakup`, so ground flatter than that never shows rock
	// and skips the noise (most open ground: slope is smooth, so neighbouring pixels branch together).
	float rock = 0.0;
	if (slope + rock_breakup > rock_slope_start) {
		float breakup = breakup_noise(world_pos.xz, rock_breakup_m);
		rock = smoothstep(rock_slope_start, rock_slope_end, slope + (breakup - 0.5) * 2.0 * rock_breakup);
	}
	// Strata detail (banding and fine grain) only where rock shows and the ground is near enough to see it;
	// far rock takes the mean colour, which saves four noise calls per pixel over most of the aerial view.
	vec3 rock_col = mix(rock_colour_a.rgb, rock_colour_b.rgb, 0.5);
	float footprint = length(fwidth(world_pos));
	vec3 relief_grad = vec3(0.0);
	float relief_h = 0.0;
	if (rock > 0.001) {
		vec4 strata = rock_strata(world_pos, footprint);
		rock_col = mix(rock_colour_a.rgb, rock_colour_b.rgb, strata.x);
		// Fine grain only where it is larger than a pixel.
		if (far_mix < 1.0) {
			float fine = value_noise(world_pos.xz * 1.7 + world_pos.y * 3.1);
			rock_col *= mix(1.0, 0.8 + 0.4 * fine, strata_strength * (1.0 - far_mix));
		}
		relief_grad += vec3(strata.yzw) * rock * strata_relief;
	}
	vec3 col = mix(ground, rock_col, rock);
	// Relief: bumps everywhere, gullies on slopes, plus the strata ledges gathered above.
	if (relief_strength > 0.0) {
		vec4 relief = ground_relief(world_pos, n, footprint);
		relief_h = relief.x;
		relief_grad += relief.yzw * relief_strength;
		// Hollows a little darker and crests a little lighter, so relief still reads in flat light.
		col *= 1.0 + clamp(relief_h / (relief_cell_m * RELIEF_SHADE_RANGE), -1.0, 1.0) * relief_shade;
	}
	// Scrub dots where the scattered plants are no longer drawn, thinner on bare rock.
	if (speckle_density > 0.0) {
		float fade_in = smoothstep(speckle_start_m, speckle_full_m, dist);
		if (fade_in > 0.0) {
			// Two layers at unrelated cell sizes and angles, so no grid of dots lines up.
			float cover = scrub_speckle(world_pos.xz, speckle_cell_m, speckle_density * 0.5, footprint);
			cover = max(cover, scrub_speckle(SPECKLE_ROTATION * world_pos.xz + 31.7, speckle_cell_m * SPECKLE_LAYER_SCALE, speckle_density * 0.5, footprint));
			col = mix(col, speckle_colour.rgb, cover * fade_in * (1.0 - 0.7 * rock));
		}
	}
	if (dot(relief_grad, relief_grad) > 0.0) {
		NORMAL = (VIEW_MATRIX * vec4(relief_normal(n, relief_grad, 1.0), 0.0)).xyz;
	}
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

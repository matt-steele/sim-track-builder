// Grass field for the .stbg runtime: short, fine, dense turf round the camera. Each chunk mesh is
// one ring's blade layout (one triangle a blade, unit height); this shader reads the grass maps at
// each blade's root to keep or drop it, size it and tint it, stands it on the terrain, shrinks it
// into the ground with distance, and keeps it at least a pixel wide so far blades resolve under
// TAA instead of shimmering. No wind by default: kept turf barely moves.
// Mesh attributes: UV is the blade's root (x, z) in the chunk; UV2.x its share of the cell's
// height, UV2.y its flower draw; COLOR.r its draw against the density map, COLOR.gb its lean
// (x, z) mapped from [-1, 1].
shader_type spatial;
render_mode cull_disabled, diffuse_lambert, specular_disabled;

// Grass maps over the terrain grid, packed so a blade costs two reads: the tint with the density
// in alpha, and the terrain height with the blade height share. Then the grid's placement: the
// world (x, z) of its first sample (a cell centre), the cell size, and its cells across and down.
uniform sampler2D field_map : source_color, filter_linear, repeat_disable;
uniform sampler2D ground_map : filter_linear, repeat_disable;
uniform vec2 grid_origin = vec2(0.0);
uniform float cell_m = 1.0;
uniform vec2 grid_cells = vec2(1.0);
// Added to the ground map's heights: the shift of the runtime's world origin.
uniform float ground_offset = 0.0;
// Tallest blade, metres, for a full height byte; the blade's width at its root, metres.
uniform float max_height_m = 0.11;
uniform float blade_width_m = 0.003;
// Narrowest a blade may look, in pixels: thinner and it flickers between frames.
uniform float min_width_px = 0.9;
// Distances over which this ring's blades shrink into the ground.
uniform float fade_begin_m = 20.0;
uniform float fade_end_m = 30.0;
// Distances over which this ring's blades grow out of the ground (an outer ring starts where the
// inner ones end); an end of 0 means the blades stand from the camera out.
uniform float fade_in_begin_m = 0.0;
uniform float fade_in_end_m = 0.0;
// Shading: root to tip shade, light through the blade, and a gain on the map's tint.
uniform float base_darken = 0.55;
uniform float tip_lighten = 1.1;
uniform float backlight = 0.25;
uniform vec3 blade_gain = vec3(1.05, 1.2, 0.95);
// A colour the blades lean to over the map's tint (straw in dry country; a mix of 0 keeps the map),
// and a gain on the map's density (sparse rules still give a full sward where tufts stand).
uniform vec3 blade_colour : source_color = vec3(0.6, 0.42, 0.16);
uniform float blade_colour_mix : hint_range(0.0, 1.0) = 0.0;
uniform float density_gain = 1.0;
// A gain on every ring's blade width (coarser blades for bunch grass).
uniform float width_gain = 1.0;
// Small flowers in the turf: the share of blades that bloom, and their colours.
uniform float flower_share = 0.004;
uniform vec3 flower_white : source_color = vec3(0.95, 0.95, 0.9);
uniform vec3 flower_yellow : source_color = vec3(0.95, 0.85, 0.25);
// How much wider than a blade a flower's stem is drawn, so its head reads.
uniform float flower_widen = 5.0;
// How far a blade's tip leans from straight, as a share of its height.
uniform float lean = 0.5;
// Wind sway at the tip, metres (0 for still turf), and its speed.
uniform float wind_m = 0.0;
uniform float wind_speed = 1.3;
// Bunch grass (dry country): blades gather in tufts about `clump_m` across, covering `clump_cover`
// of the ground, with the tallest blades at a tuft's heart. A `clump_m` of 0 keeps an even turf.
uniform float clump_m = 0.0;
uniform float clump_cover = 0.5;

varying float along;
varying vec3 tint;
varying float flower;

// A number in [0, 1) for a grid cell.
float clump_hash(vec2 cell) {
	vec3 p3 = fract(vec3(cell.xyx) * 0.1031);
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.x + p3.y) * p3.z);
}

// How much of a tuft a root at `xz` is in: 0 between tufts, 1 at a tuft's heart.
float clump_share(vec2 xz) {
	vec2 p = xz / clump_m;
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	float n = mix(mix(clump_hash(i), clump_hash(i + vec2(1.0, 0.0)), f.x), mix(clump_hash(i + vec2(0.0, 1.0)), clump_hash(i + vec2(1.0, 1.0)), f.x), f.y);
	return smoothstep(1.0 - clump_cover, 1.0 - clump_cover * 0.5, n);
}

void vertex() {
	along = clamp(VERTEX.y, 0.0, 1.0);
	vec3 root_local = vec3(UV.x, 0.0, UV.y);
	vec3 root = (MODEL_MATRIX * vec4(root_local, 1.0)).xyz;
	// The root's place on the grass maps (texel centres line up with the grid's samples).
	vec2 map_uv = ((root.xz - grid_origin) / cell_m + 0.5) / grid_cells;
	// The root stands on the terrain: the chunk node sits at height 0, the ground map holds heights.
	vec2 ground = textureLod(ground_map, map_uv, 0.0).rg;
	root.y = ground.r + ground_offset;
	// Shrink with distance from the camera; a dropped or faded blade has no area and costs no pixels.
	float dist = length(root - INV_VIEW_MATRIX[3].xyz);
	float fade = (1.0 - smoothstep(fade_begin_m, fade_end_m, dist)) * (fade_in_end_m > 0.0 ? smoothstep(fade_in_begin_m, fade_in_end_m, dist) : 1.0);
	vec4 field = vec4(0.0);
	// Past the fade (most of a ring's square) skip the second read: neighbouring blades branch together.
	if (fade > 0.0) {
		field = textureLod(field_map, map_uv, 0.0);
	}
	float inside = step(0.0, map_uv.x) * step(map_uv.x, 1.0) * step(0.0, map_uv.y) * step(map_uv.y, 1.0);
	float tall = ground.g * max_height_m * UV2.x * step(COLOR.r, field.a * density_gain) * inside * fade;
	// Bunch grass: drop blades between tufts and dome each tuft (only where blades still stand).
	if (clump_m > 0.0 && tall > 0.0) {
		float tuft = clump_share(root.xz);
		tall *= step(0.001, tuft) * mix(0.35, 1.0, tuft);
	}
	// A dropped or faded blade collapses onto its root: no area, and none of the shaping below.
	flower = 0.0;
	if (tall <= 0.0) {
		VERTEX = root_local;
	} else {
		// At least `min_width_px` wide: the metres a pixel spans at this distance.
		float pixel_m = dist / (0.5 * VIEWPORT_SIZE.y * PROJECTION_MATRIX[1][1]);
		// 0 a plain blade, 1 a white flower, 2 a yellow one (the lower half of the draw).
		flower = step(UV2.y, flower_share) + step(UV2.y, flower_share * 0.5);
		float widen = max(width_gain, min_width_px * pixel_m / blade_width_m) * mix(1.0, flower_widen, step(0.5, flower));
		vec3 shape = VERTEX - vec3(root_local.x, VERTEX.y, root_local.z);
		float sway = wind_m * along * along * sin(TIME * wind_speed + root.x * 0.3 + root.z * 0.2);
		vec2 tilt = (COLOR.gb * 2.0 - 1.0) * lean * along * tall;
		VERTEX = root_local + vec3(shape.x * widen + sway + tilt.x, along * tall, shape.z * widen + tilt.y);
	}
	VERTEX.y += root.y - MODEL_MATRIX[3].y;
	NORMAL = vec3(0.0, 1.0, 0.0);
	tint = mix(field.rgb * blade_gain, blade_colour, blade_colour_mix);
}

void fragment() {
	// Both faces light like the ground: the back face's normal is flipped, so flip it back up.
	NORMAL = FRONT_FACING ? NORMAL : -NORMAL;
	vec3 grass = tint * mix(base_darken, tip_lighten, along);
	// A flower blade turns white or yellow toward its tip.
	vec3 bloom = mix(flower_white, flower_yellow, step(1.5, flower));
	ALBEDO = mix(grass, bloom, step(0.5, flower) * smoothstep(0.6, 0.95, along));
	ROUGHNESS = 0.85;
	SPECULAR = 0.15;
	BACKLIGHT = grass * backlight * along;
}

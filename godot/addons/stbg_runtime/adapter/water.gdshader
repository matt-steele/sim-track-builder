// Open water for coasts and lagoons (stbg lighting.water). No textures: wave normals come from
// a sum of travelling sine waves, depth tint and shore foam from the depth buffer.
shader_type spatial;
render_mode blend_mix, depth_draw_opaque, cull_back, specular_schlick_ggx;

uniform vec3 shallow_colour : source_color = vec3(0.10, 0.45, 0.50);
uniform vec3 deep_colour : source_color = vec3(0.01, 0.12, 0.22);
uniform float depth_fade_m = 6.0;
uniform float wave_height_m = 0.35;
uniform float wave_length_m = 14.0;
uniform float wave_speed = 0.8;
uniform float roughness_value = 0.06;
uniform float foam_width_m = 0.6;
uniform float normal_strength = 1.2;
uniform float sun_glitter = 1.0;
uniform sampler2D depth_texture : hint_depth_texture, repeat_disable, filter_nearest;

// Height of one travelling wave at world position `p`, direction `dir`, and its slope.
vec3 wave(vec2 p, vec2 dir, float length_m, float amp, float t) {
	float k = 6.2831853 / length_m;
	float phase = dot(p, dir) * k + t * wave_speed * k * 2.0;
	float h = sin(phase) * amp;
	float slope = cos(phase) * amp * k;
	return vec3(h, dir * slope);
}

// Sum of five waves, all heading within about 40 degrees of one wind direction: crossing waves at right angles read as a grid.
// Sum of five waves: x is the height, yz the slope along world x and z.
vec3 waves(vec2 p, float t, float detail) {
	// Warp the lookup position with slow, off-axis swells so the wave crests do not line up into a visible repeating grid.
	p += wave_length_m * 0.35 * vec2(sin(p.y / (wave_length_m * 7.3) + 1.3), sin(p.x / (wave_length_m * 5.1)));
	vec3 d = wave(p, normalize(vec2(1.0, -0.55)), wave_length_m * 0.11, wave_height_m * 0.12 * detail, t);
	vec3 e = wave(p, normalize(vec2(1.0, 0.85)), wave_length_m * 0.06, wave_height_m * 0.07 * detail, t);
	vec3 a = wave(p, normalize(vec2(1.0, 0.1)), wave_length_m, wave_height_m, t);
	vec3 b = wave(p, normalize(vec2(1.0, 0.55)), wave_length_m * 0.55, wave_height_m * 0.5, t);
	vec3 c = wave(p, normalize(vec2(1.0, -0.25)), wave_length_m * 0.23, wave_height_m * 0.25 * detail, t);
	return a + b + c + d + e;
}

// Value noise for the break-up detail that stops the sine waves reading as a regular grid.
float hash2(vec2 p) {
	vec3 p3 = fract(vec3(p.xyx) * 0.1031);
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.x + p3.y) * p3.z);
}

float vnoise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(hash2(i), hash2(i + vec2(1.0, 0.0)), f.x), mix(hash2(i + vec2(0.0, 1.0)), hash2(i + vec2(1.0, 1.0)), f.x), f.y);
}

// Slope (along world x and z) of two moving noise layers at different scales and headings.
vec2 noise_slope(vec2 p, float t, float detail) {
	float e = 0.15;
	vec2 q = p / (wave_length_m * 0.18) + vec2(t * 0.05, -t * 0.03);
	vec2 q2 = mat2(vec2(0.8, 0.6), vec2(-0.6, 0.8)) * p / (wave_length_m * 0.07) + vec2(-t * 0.08, t * 0.05);
	float c = vnoise(q) + 0.5 * vnoise(q2) * detail;
	float cx = vnoise(q + vec2(e, 0.0)) + 0.5 * vnoise(q2 + vec2(e, 0.0)) * detail;
	float cz = vnoise(q + vec2(0.0, e)) + 0.5 * vnoise(q2 + vec2(0.0, e)) * detail;
	return vec2(cx - c, cz - c) / e * wave_height_m * 0.4;
}

varying vec3 world_pos;

void vertex() {
	world_pos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	// The surface stays flat: the waves live in the normals, which cost nothing and do not alias
	// on the coarse mesh.
}

void fragment() {
	// Normal from the wave slopes.
	// Small waves fade with distance so far water does not shimmer; the big swells carry on, only
	// weakened, so the open sea still reads as moving water out to the horizon.
	float dist = length(VERTEX);
	float detail = 1.0 - smoothstep(40.0, 300.0, dist);
	vec3 w = waves(world_pos.xz, TIME, detail);
	// Patchy strength breaks the long straight stripes of the sines; the noise layers add irregular ripples.
	w.yz *= 0.45 + 1.1 * vnoise(world_pos.xz / (wave_length_m * 2.7));
	w.yz += noise_slope(world_pos.xz, TIME, detail);
	w.yz *= 1.0 - 0.6 * smoothstep(300.0, 3000.0, dist);
	vec3 n_world = normalize(vec3(-w.y * normal_strength, 1.0, -w.z * normal_strength));
	NORMAL = normalize((VIEW_MATRIX * vec4(n_world, 0.0)).xyz);
	// Depth of water below the surface along the view ray.
	float scene_depth = texture(depth_texture, SCREEN_UV).x;
	vec3 ndc = vec3(SCREEN_UV * 2.0 - 1.0, scene_depth);
	vec4 scene_view = INV_PROJECTION_MATRIX * vec4(ndc, 1.0);
	scene_view.xyz /= scene_view.w;
	float water_depth = max(0.0, -scene_view.z - (-VERTEX.z));
	float depth_mix = 1.0 - exp(-water_depth / max(depth_fade_m, 0.01));
	vec3 tint = mix(shallow_colour, deep_colour, depth_mix);
	// Foam where the water is shallowest.
	float foam = 1.0 - smoothstep(0.0, foam_width_m, water_depth);
	ALBEDO = mix(tint, vec3(0.9), foam * 0.6);
	ALPHA = clamp(mix(0.35, 0.97, depth_mix) + foam * 0.4, 0.0, 1.0);
	// Crests catch a little foam; the sun glitters on the small waves.
	float crest = smoothstep(wave_height_m * 1.3, wave_height_m * 1.9, w.x);
	ALBEDO = mix(ALBEDO, vec3(0.95), crest * 0.3);
	ROUGHNESS = mix(roughness_value, 0.6, max(foam, crest * 0.5)) / max(sun_glitter, 0.1);
	METALLIC = 0.0;
	SPECULAR = 0.5;
}

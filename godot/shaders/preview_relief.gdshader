// Preview-only relief overlay (U-23): drawn over the ground in the 3D preview so hills
// read at a glance. It adds a soft hillshade (light from the north-west, whatever the
// camera does), a faint height tint and contour lines every `contour_interval_m` metres.
// It is never part of the export; the export's own land shader is untouched.
shader_type spatial;
render_mode blend_mix, unshaded, cull_back, depth_draw_never;

// Metres between contour lines, and how wide a line is in pixels.
uniform float contour_interval_m = 5.0;
uniform float contour_width_px = 1.2;
// Strength of the hillshade, the height tint and the contour lines, 0 to 1.
uniform float shade_strength = 0.55;
uniform float tint_strength = 0.18;
uniform float contour_strength = 0.35;
// Height range, metres, that the tint runs across (blue-green low, warm high).
uniform float tint_low_m = 0.0;
uniform float tint_high_m = 30.0;
// Direction the light comes from (towards the light), world space.
uniform vec3 light_direction = vec3(-0.5, 0.7, -0.5);

varying float v_height;
varying vec3 v_world_normal;

void vertex() {
	v_height = VERTEX.y;
	v_world_normal = normalize((MODEL_NORMAL_MATRIX * NORMAL));
}

void fragment() {
	// Hillshade: how much the surface faces the light, centred on a flat surface.
	vec3 light = normalize(light_direction);
	float lit = dot(normalize(v_world_normal), light) - light.y;
	// Height tint from low to high.
	float t = clamp((v_height - tint_low_m) / max(tint_high_m - tint_low_m, 0.001), 0.0, 1.0);
	vec3 tint = mix(vec3(0.1, 0.35, 0.5), vec3(0.9, 0.7, 0.35), t);
	// Contour lines: distance to the nearest multiple of the interval, in pixels.
	float level = v_height / contour_interval_m;
	float line = 1.0 - smoothstep(0.0, contour_width_px, abs(fract(level + 0.5) - 0.5) / max(fwidth(level), 0.00001));
	// Layer them: shade (dark or light), then tint, then contour lines on top.
	vec3 colour = lit < 0.0 ? vec3(0.0) : vec3(1.0);
	float alpha = clamp(abs(lit) * 2.0, 0.0, 1.0) * shade_strength;
	colour = mix(colour, tint, tint_strength / max(alpha + tint_strength, 0.0001));
	alpha = clamp(alpha + tint_strength, 0.0, 1.0);
	colour = mix(colour, vec3(0.05), line * contour_strength);
	alpha = max(alpha, line * contour_strength);
	ALBEDO = colour;
	ALPHA = alpha;
}

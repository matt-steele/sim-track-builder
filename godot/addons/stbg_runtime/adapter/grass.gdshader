// Grass blades for the runtime's grass tiers: a base-to-tip colour gradient, wind that bends the
// tips, back-light so blades glow against the sun, and widening with distance so far blades never
// shrink below a pixel. The mesh is unit-height blades (one, a clump or a patch) whose UV is each
// blade's root; instance colour tints it.
shader_type spatial;
render_mode cull_disabled, specular_schlick_ggx;

uniform float wind_strength = 0.22;
uniform float wind_speed = 1.3;
uniform float wind_scale = 0.12;
uniform float base_darken = 0.55;
uniform float tip_lighten = 1.05;
uniform float backlight = 0.2;
// Gain on the map's tint (linear RGB): lit blades stand at a grazing angle to the sun and read
// darker and yellower than the flat ground under them, so they are lifted toward its green.
uniform vec3 blade_gain = vec3(1.15, 1.45, 1.0);
uniform float thicken_start_m = 15.0;
uniform float thicken_per_m = 0.012;
uniform float max_thicken = 8.0;

varying float blade_height;

void vertex() {
	blade_height = clamp(VERTEX.y, 0.0, 1.0);
	// The blade's root in world space drives wind phase, so neighbours sway together in waves.
	vec3 blade_root = vec3(UV.x, 0.0, UV.y);
	vec3 root = (MODEL_MATRIX * vec4(blade_root, 1.0)).xyz;
	float t = TIME * wind_speed;
	float gust = sin(root.x * wind_scale + t) + sin(root.z * wind_scale * 1.3 + t * 1.7);
	float flutter = sin(root.x * wind_scale * 4.0 + root.z * wind_scale * 3.0 + t * 3.1) * 0.3;
	// Tips move most: the bend grows with the square of the height along the blade.
	float bend = blade_height * blade_height * wind_strength;
	VERTEX.x += (gust + flutter) * bend;
	VERTEX.z += sin(root.x * wind_scale * 0.7 - t * 1.3) * bend;
	// Far blades widen about their own root with distance, up to a limit.
	float dist = length((VIEW_MATRIX * vec4(root, 1.0)).xyz);
	float widen = 1.0 + min(max(dist - thicken_start_m, 0.0) * thicken_per_m, max_thicken);
	VERTEX.xz = blade_root.xz + (VERTEX.xz - blade_root.xz) * widen;
}

void fragment() {
	vec3 tint = COLOR.rgb * blade_gain;
	ALBEDO = tint * mix(base_darken, tip_lighten, blade_height);
	ROUGHNESS = 0.85;
	SPECULAR = 0.15;
	// Light passing through thin blades.
	BACKLIGHT = tint * backlight * blade_height;
}

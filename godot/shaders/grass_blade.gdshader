// Grass blade shader (env-1, Temperate): wind sway that grows with blade height, a darker
// root and a lighter tip, and a little light shining through the blade. Every value is a
// uniform set from the package manifest's `vegetation.grass.look`, so a preset tunes it with
// no code change. The defaults do nothing, so a package without a look draws as before.
shader_type spatial;
render_mode cull_disabled, diffuse_burley, specular_disabled;

// Sway distance of a blade's tip, metres (0 is still air).
uniform float wind_strength_m = 0.0;
// Sway speed, radians per second.
uniform float wind_speed = 1.6;
// Wavelength of the gusts across the ground, metres.
uniform float wind_wavelength_m = 18.0;
// How much darker the blade root is than its colour, 0 to 1.
uniform float base_darken : hint_range(0.0, 1.0) = 0.0;
// How much lighter the blade tip is than its colour, 0 to 1.
uniform float tip_lighten : hint_range(0.0, 1.0) = 0.0;
// Light that shines through the blade when the sun is behind it, 0 to 1.
uniform float translucency : hint_range(0.0, 1.0) = 0.0;

varying float blade_height;

void vertex() {
	// The mesh is one metre tall, so its height is how far up the blade this vertex is.
	blade_height = clamp(VERTEX.y, 0.0, 1.0);
	// Gusts travel across the ground: the phase comes from the blade's place in the world.
	vec3 root = MODEL_MATRIX[3].xyz;
	float phase = (root.x + root.z * 0.6) * 6.2831853 / max(wind_wavelength_m, 0.1) + TIME * wind_speed;
	// Sway bends the tip most (squared) and scales with the instance's own height.
	float bend = blade_height * blade_height * wind_strength_m;
	VERTEX.x += sin(phase) * bend;
	VERTEX.z += cos(phase * 0.7) * bend * 0.5;
}

void fragment() {
	// Root to tip: darken the root, lighten the tip.
	vec3 root_colour = COLOR.rgb * (1.0 - base_darken);
	vec3 tip_colour = mix(COLOR.rgb, vec3(1.0), tip_lighten * 0.5);
	ALBEDO = mix(root_colour, tip_colour, blade_height);
	ROUGHNESS = 1.0;
	// Backlight: the blades are thin, so the sun shows through them.
	BACKLIGHT = ALBEDO * translucency;
}

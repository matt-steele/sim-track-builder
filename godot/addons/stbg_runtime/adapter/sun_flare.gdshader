// A faint lens-flare ghost for the .stbg runtime: a few soft discs along the line from the sun
// through the middle of the screen, as a camera lens reflects a low sun. Drawn added over the
// frame; dimmed when something stands in front of the sun (the frame is dark where it is).
shader_type canvas_item;
render_mode blend_add, unshaded;

uniform sampler2D screen : hint_screen_texture, filter_linear;
// The sun's place on the screen (0 to 1 each way) and the flare's strength (0 off).
uniform vec2 sun_uv = vec2(0.5);
uniform float strength = 0.0;
// Screen width over height, so the ghosts are round.
uniform float aspect = 1.0;
// Each ghost: x its place along the sun-to-middle line (0 the sun, 1 the middle, past 1 beyond
// it), y its radius in screen heights, z its brightness. Up to four.
uniform vec4 ghost_a = vec4(0.55, 0.030, 0.050, 0.0);
uniform vec4 ghost_b = vec4(1.25, 0.075, 0.035, 0.0);
uniform vec4 ghost_c = vec4(1.70, 0.020, 0.060, 0.0);
uniform vec4 ghost_d = vec4(2.10, 0.110, 0.020, 0.0);
// The ghosts' colour: warm, as the sunset light they reflect.
uniform vec3 tint : source_color = vec3(1.0, 0.82, 0.5);
// How bright the frame at the sun must be for the sun to count as in sight.
uniform float clear_from = 0.75;
uniform float clear_to = 0.98;

// A soft disc of radius `r` and brightness `gain` at `along` on the sun-to-middle line.
float ghost(vec2 uv, vec4 g) {
	vec2 at = sun_uv + (vec2(0.5) - sun_uv) * g.x;
	vec2 d = (uv - at) * vec2(aspect, 1.0);
	return g.z * (1.0 - smoothstep(g.y * 0.55, g.y, length(d)));
}

void fragment() {
	// In sight: the frame is near white where the sun is when nothing blocks it.
	vec3 at_sun = textureLod(screen, sun_uv, 0.0).rgb;
	float clear = smoothstep(clear_from, clear_to, dot(at_sun, vec3(0.3333)));
	float sum = ghost(SCREEN_UV, ghost_a) + ghost(SCREEN_UV, ghost_b) + ghost(SCREEN_UV, ghost_c) + ghost(SCREEN_UV, ghost_d);
	COLOR = vec4(tint * sum * strength * clear, 1.0);
}

// Sky for the track preview (T-057, environment shader): a gradient from the
// horizon to the zenith, a darker ground below the horizon, and a soft sun disc in
// the direction of the scene's first directional light. Its colours are uniforms,
// so a viewer (or Formula Libre) can retint it per track and time of day.
shader_type sky;

uniform vec3 zenith_colour : source_color = vec3(0.28, 0.45, 0.72);
uniform vec3 horizon_colour : source_color = vec3(0.70, 0.78, 0.86);
uniform vec3 ground_colour : source_color = vec3(0.30, 0.32, 0.30);
// How quickly the sky turns from horizon to zenith colour (higher is sooner).
uniform float zenith_curve = 2.5;
// Sun disc: angular radius and glow size, degrees, and brightness.
uniform float sun_radius_deg = 0.6;
uniform float sun_glow_deg = 6.0;
uniform float sun_strength = 4.0;
// How fast the ground colour takes over below the horizon, and the glow's brightness.
const float GROUND_FADE = 8.0;
const float GLOW_STRENGTH = 0.25;

void sky() {
	// Sky gradient above the horizon, ground colour below.
	float up = EYEDIR.y;
	float t = 1.0 - pow(1.0 - clamp(up, 0.0, 1.0), zenith_curve);
	vec3 colour = up >= 0.0 ? mix(horizon_colour, zenith_colour, t) : mix(horizon_colour, ground_colour, clamp(-up * GROUND_FADE, 0.0, 1.0));
	// A disc and glow round the sun, coloured by the light.
	if (LIGHT0_ENABLED && !AT_CUBEMAP_PASS) {
		float angle = degrees(acos(clamp(dot(EYEDIR, LIGHT0_DIRECTION), -1.0, 1.0)));
		float disc = 1.0 - smoothstep(sun_radius_deg, sun_radius_deg * 1.5, angle);
		float glow = 1.0 - smoothstep(0.0, sun_glow_deg, angle);
		colour += LIGHT0_COLOR * (disc * sun_strength + glow * glow * GLOW_STRENGTH);
	}
	COLOR = colour;
}

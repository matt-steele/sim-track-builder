// Sky for the track preview (T-057, environment shader): a gradient from the horizon
// to the zenith, a darker ground below the horizon, procedural clouds with a coverage
// control, and a soft sun disc in the direction of the scene's first directional light.
// Its colours are uniforms set from the core's light rig (sky_rig.gd), so the sky, the
// sun and the clouds follow the track's place, date, time and weather. Formula Libre
// can adopt the same shader and feed it the same rig.
shader_type sky;

uniform vec3 zenith_colour : source_color = vec3(0.28, 0.45, 0.72);
uniform vec3 horizon_colour : source_color = vec3(0.70, 0.78, 0.86);
uniform vec3 ground_colour : source_color = vec3(0.30, 0.32, 0.30);
// How quickly the sky turns from horizon to zenith colour (higher is sooner).
uniform float zenith_curve = 2.5;
// Sun disc: angular radius and glow size, degrees, and brightness. `sun_disc` (0 to 1)
// fades the disc and glow out, as cloud covers the sun.
uniform float sun_radius_deg = 0.6;
uniform float sun_glow_deg = 6.0;
uniform float sun_strength = 4.0;
uniform float sun_disc = 1.0;
// Clouds: the share of the sky covered (0 clear, 1 overcast), the colour of a cloud's
// sunlit side and of its shaded underside.
uniform float cloud_cover = 0.0;
uniform vec3 cloud_lit : source_color = vec3(1.0);
uniform vec3 cloud_shade : source_color = vec3(0.55, 0.58, 0.62);
// How big the clouds look (higher is smaller), and how fast they drift, per second.
uniform float cloud_scale = 2.2;
uniform float cloud_drift = 0.004;
// How fast the ground colour takes over below the horizon, and the glow's brightness.
const float GROUND_FADE = 8.0;
const float GLOW_STRENGTH = 0.25;
// Clouds fade out just above the horizon, where the plane they sit on runs away.
const float CLOUD_HORIZON_FADE = 0.12;
// Added to the height before projecting, so the cloud plane is a dome and not a plane.
const float CLOUD_DOME = 0.18;
// Noise: octaves of value noise, and how each one scales in size and weight.
const int OCTAVES = 5;
const float LACUNARITY = 2.03;
const float GAIN = 0.5;
// Where a fully covered sky's density band sits, and how soft a cloud's edge is.
const float EDGE_SOFTNESS = 0.18;
// How much deeper a cloud's lit side reads toward the sun than away from it.
const float LIT_SHARE = 0.85;

// A hash of a 2D lattice point to 0..1.
float hash(vec2 p) {
	p = fract(p * vec2(123.34, 456.21));
	p += dot(p, p + 45.32);
	return fract(p.x * p.y);
}

// Smooth value noise, 0..1.
float value_noise(vec2 p) {
	vec2 cell = floor(p);
	vec2 f = fract(p);
	vec2 u = f * f * (3.0 - 2.0 * f);
	float a = hash(cell);
	float b = hash(cell + vec2(1.0, 0.0));
	float c = hash(cell + vec2(0.0, 1.0));
	float d = hash(cell + vec2(1.0, 1.0));
	return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

// Fractal noise: several octaves of value noise, 0..1.
float fbm(vec2 p) {
	float sum = 0.0;
	float weight = 0.5;
	float total = 0.0;
	for (int i = 0; i < OCTAVES; i++) {
		sum += weight * value_noise(p);
		total += weight;
		p *= LACUNARITY;
		weight *= GAIN;
	}
	return sum / total;
}

// How thick the cloud is toward `dir` (0 none, 1 solid), for the set coverage.
float cloud_density(vec3 dir) {
	// Project the direction onto a dome of clouds so they shrink toward the horizon.
	vec2 plane = dir.xz / (dir.y + CLOUD_DOME);
	float noise = fbm(plane * cloud_scale + vec2(TIME * cloud_drift, 0.0));
	// Coverage slides the threshold: more cover lets more of the noise through.
	float threshold = 1.0 - cloud_cover;
	float density = smoothstep(threshold - EDGE_SOFTNESS, threshold + EDGE_SOFTNESS, noise + (cloud_cover - 0.5) * 0.3);
	return density * smoothstep(0.0, CLOUD_HORIZON_FADE, dir.y);
}

void sky() {
	// Sky gradient above the horizon, ground colour below.
	float up = EYEDIR.y;
	float t = 1.0 - pow(1.0 - clamp(up, 0.0, 1.0), zenith_curve);
	vec3 colour = up >= 0.0 ? mix(horizon_colour, zenith_colour, t) : mix(horizon_colour, ground_colour, clamp(-up * GROUND_FADE, 0.0, 1.0));
	float sun_cos = 0.0;
	if (LIGHT0_ENABLED && !AT_CUBEMAP_PASS) {
		sun_cos = dot(EYEDIR, LIGHT0_DIRECTION);
		// A disc and glow round the sun, coloured by the light.
		float angle = degrees(acos(clamp(sun_cos, -1.0, 1.0)));
		float disc = 1.0 - smoothstep(sun_radius_deg, sun_radius_deg * 1.5, angle);
		float glow = 1.0 - smoothstep(0.0, sun_glow_deg, angle);
		colour += LIGHT0_COLOR * sun_disc * (disc * sun_strength + glow * glow * GLOW_STRENGTH);
	}
	// Clouds over the sky, lit on the side facing the sun.
	if (cloud_cover > 0.0 && up > 0.0 && !AT_CUBEMAP_PASS) {
		float density = cloud_density(EYEDIR);
		float facing = LIGHT0_ENABLED ? clamp(sun_cos * 0.5 + 0.5, 0.0, 1.0) : 0.0;
		vec3 cloud = mix(cloud_shade, cloud_lit, facing * LIT_SHARE * (1.0 - density * 0.5));
		colour = mix(colour, cloud, density);
	}
	COLOR = colour;
}

// Sky of the .stbg runtime: colour gradient, drifting clouds and a sun disc with glow. Used when
// lighting.post gives sky colours (it replaces a panorama sky, which ignores them).
shader_type sky;

uniform vec3 sky_top_colour : source_color = vec3(0.25, 0.45, 0.8);
uniform vec3 sky_horizon_colour : source_color = vec3(0.65, 0.75, 0.85);
uniform vec3 ground_colour : source_color = vec3(0.55, 0.55, 0.5);
uniform float cloud_cover : hint_range(0.0, 1.0) = 0.45;
uniform float cloud_scale = 1.6;
uniform float cloud_speed = 0.004;
uniform vec3 cloud_light_colour : source_color = vec3(1.0, 0.98, 0.95);
uniform vec3 cloud_shade_colour : source_color = vec3(0.55, 0.62, 0.72);
uniform float sun_disc_deg = 1.6;
uniform float sun_glow = 0.35;
// Soft edge of the disc, as a fraction of its angular radius, and the disc's peak brightness.
// Kept low so tonemapping and bloom do not smear a hard HDR dot into an oval at ultrawide.
uniform float sun_edge_softness = 0.6;
uniform float sun_disc_energy = 6.0;
// Width (degrees) and falloff power of the wide halo round the disc.
uniform float sun_halo_deg = 12.0;
uniform float sun_halo_power = 2.5;

// Hash without sin(), which loses precision on some GPUs and left cloud edges blocky.
float hash(vec2 p) {
	vec3 p3 = fract(vec3(p.xyx) * 0.1031);
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.x + p3.y) * p3.z);
}

float value_noise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
	return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
}

// Four octaves of value noise, rotated each octave so the cloud field has no grid.
float fbm(vec2 p) {
	float sum = 0.0;
	float amp = 0.5;
	mat2 rot = mat2(vec2(0.8, 0.6), vec2(-0.6, 0.8));
	for (int i = 0; i < 4; i++) {
		sum += amp * value_noise(p);
		p = rot * p * 2.03;
		amp *= 0.5;
	}
	return sum;
}

void sky() {
	vec3 dir = EYEDIR;
	float up = clamp(dir.y, -1.0, 1.0);
	// Gradient: horizon to zenith above, a single ground colour below.
	vec3 col = mix(sky_horizon_colour, sky_top_colour, pow(clamp(up, 0.0, 1.0), 0.45));
	col = mix(col, ground_colour, smoothstep(0.0, -0.08, up));
	// Sun disc and glow, from the first directional light (the sun).
	vec3 sun_dir = LIGHT0_DIRECTION;
	float cos_angle = dot(dir, sun_dir);
	// Work in angle, so the disc and halo are round on the sphere at any aspect ratio or FOV.
	float angle = degrees(acos(clamp(cos_angle, -1.0, 1.0)));
	float radius = sun_disc_deg * 0.5;
	float disc = 1.0 - smoothstep(radius * (1.0 - sun_edge_softness), radius, angle);
	float halo = pow(1.0 - smoothstep(0.0, sun_halo_deg, angle), sun_halo_power);
	float glow = halo * sun_glow;
	vec3 sun_col = LIGHT0_COLOR * min(LIGHT0_ENERGY, 1.0);
	// Clouds on a plane above the viewer, fading out toward the horizon.
	if (up > 0.02 && !AT_CUBEMAP_PASS) {
		vec2 uv = dir.xz / (up + 0.18) * cloud_scale + vec2(TIME * cloud_speed, 0.0);
		float density = fbm(uv);
		float cover = smoothstep(1.0 - cloud_cover, 1.0 - cloud_cover + 0.4, density);
		// Clouds facing the sun are brighter, their far edge shaded.
		float lit = clamp(0.5 + 0.5 * (fbm(uv + sun_dir.xz * 0.15) - density) * 3.0, 0.0, 1.0);
		vec3 cloud = mix(cloud_shade_colour, cloud_light_colour, lit);
		float fade = smoothstep(0.02, 0.2, up);
		col = mix(col, cloud, cover * fade);
		disc *= 1.0 - cover * fade;
	}
	col += sun_col * glow + sun_col * disc * sun_disc_energy;
	COLOR = col;
}

// Physically based clear sky for the .stbg runtime: single Rayleigh and Mie scattering with ozone
// absorption (Nishita 1993, constants after Hillaire 2020), soft clouds and a limb-darkened sun
// disc. The constants are uniforms set from loader/atmosphere.gd so the sun light and the sky
// always agree; the defaults below only matter before that happens. The scattering is worked out
// at half resolution (it is smooth) and the sun disc and clouds are added at full resolution.
// No TIME: the sky only re-renders its radiance map when the sun moves.
shader_type sky;
render_mode use_quarter_res_pass;

uniform float planet_radius_m = 6360000.0;
uniform float atmosphere_radius_m = 6460000.0;
uniform vec3 rayleigh_beta = vec3(5.802e-6, 13.558e-6, 33.1e-6);
uniform float rayleigh_scale_height_m = 8000.0;
uniform float mie_scattering = 3.996e-6;
uniform float mie_extinction = 4.44e-6;
uniform float mie_scale_height_m = 1200.0;
uniform float mie_asymmetry = 0.8;
uniform vec3 ozone_absorption = vec3(0.650e-6, 1.881e-6, 0.085e-6);
uniform float ozone_peak_m = 25000.0;
uniform float ozone_half_width_m = 15000.0;
// Aerosol multiplier (1 crisp to 10 hazy).
uniform float turbidity = 3.0;
// Sun energy above the atmosphere (Godot energy; times pi gives irradiance).
uniform float sun_energy_top = 3.2;
// Height of the viewer above sea level, metres.
uniform float viewer_altitude_m = 200.0;
// Sun disc: angular diameter and how much brighter than the sky it is drawn (kept modest so the
// tone mapper does not smear it).
uniform float sun_disc_deg = 0.53;
uniform float sun_disc_gain = 40.0;
// Glare round the sun: a bright core that hides the disc's edge and a faint wide halo, as light
// scatters in a lens or an eye. Widths in degrees; gains relative to the disc's.
uniform float sun_core_deg = 1.4;
uniform float sun_core_gain = 0.35;
uniform float sun_glare_deg = 3.0;
uniform float sun_glare_gain = 0.08;
uniform float sun_halo_deg = 6.0;
uniform float sun_halo_gain = 0.0015;
// A wide warm aureole, the haze lit up round the sun that tints clouds near it; and the warm tint
// the glare takes (the disc itself keeps the air's colour).
uniform float sun_aureole_deg = 10.0;
uniform float sun_aureole_gain = 0.005;
uniform vec3 sun_glare_tint : source_color = vec3(1.0, 0.66, 0.3);
// The tint of the hot core round the disc: a yellow white, so the blown-out middle reads warm.
uniform vec3 sun_core_tint : source_color = vec3(1.0, 0.86, 0.62);
// A low sun's light crosses so much air that its glow is cut short; a high sun's is not. The
// glow's widths grow from 1x at `sun_bloom_low_deg` of elevation to `sun_bloom_high_scale` at
// `sun_bloom_high_deg` and above.
uniform float sun_bloom_low_deg = 5.0;
uniform float sun_bloom_high_deg = 15.0;
uniform float sun_bloom_high_scale = 2.0;
// Clouds: cover 0 to 1, scale of the pattern, and their brightness relative to the sunlight.
uniform float cloud_cover : hint_range(0.0, 1.0) = 0.3;
uniform float cloud_scale = 1.6;
uniform float cloud_albedo = 0.9;
// Ground below the horizon (albedo of the land seen far off), lit by sun and sky.
uniform vec3 ground_albedo : source_color = vec3(0.12, 0.14, 0.1);
// Integration steps along the view ray and toward the sun.
const int VIEW_STEPS = 16;
const int LIGHT_STEPS = 4;

// Distance along `dir` from `origin` to the sphere of `radius` (centred at 0), or -1.
float ray_sphere(vec3 origin, vec3 dir, float radius) {
	float b = dot(origin, dir);
	float c = dot(origin, origin) - radius * radius;
	float d = b * b - c;
	if (d < 0.0) {
		return -1.0;
	}
	float s = sqrt(d);
	return (-b - s > 0.0) ? -b - s : -b + s;
}

// Densities at a height: x Rayleigh, y Mie, z ozone.
vec3 densities(float height) {
	float ozone = max(0.0, 1.0 - abs(height - ozone_peak_m) / ozone_half_width_m);
	return vec3(exp(-height / rayleigh_scale_height_m), exp(-height / mie_scale_height_m), ozone);
}

// Extinction per metre for summed densities `d`.
vec3 extinction(vec3 d) {
	return rayleigh_beta * d.x + vec3(mie_extinction * turbidity * d.y) + ozone_absorption * d.z;
}

// Transmittance from point `p` to space toward `sun` (0 if the planet is in the way).
vec3 sun_transmittance(vec3 p, vec3 sun) {
	if (ray_sphere(p, sun, planet_radius_m) > 0.0) {
		return vec3(0.0);
	}
	float len = ray_sphere(p, sun, atmosphere_radius_m);
	float step_len = len / float(LIGHT_STEPS);
	vec3 sum = vec3(0.0);
	for (int i = 0; i < LIGHT_STEPS; i++) {
		vec3 q = p + sun * (float(i) + 0.5) * step_len;
		sum += densities(length(q) - planet_radius_m);
	}
	return exp(-extinction(sum * step_len));
}

float rayleigh_phase(float mu) {
	return 3.0 / (16.0 * PI) * (1.0 + mu * mu);
}

float mie_phase(float mu) {
	float g = mie_asymmetry;
	float g2 = g * g;
	return 3.0 / (8.0 * PI) * ((1.0 - g2) * (1.0 + mu * mu)) / ((2.0 + g2) * pow(1.0 + g2 - 2.0 * g * mu, 1.5));
}

// In-scattered radiance along `dir` (rgb) and the view transmittance (a, mean), for a sun of
// irradiance `sun_irradiance` from `sun`.
vec4 scatter(vec3 dir, vec3 sun, vec3 sun_irradiance) {
	vec3 origin = vec3(0.0, planet_radius_m + viewer_altitude_m, 0.0);
	float to_top = ray_sphere(origin, dir, atmosphere_radius_m);
	float to_ground = ray_sphere(origin, dir, planet_radius_m);
	float len = to_ground > 0.0 ? min(to_ground, to_top) : to_top;
	float step_len = len / float(VIEW_STEPS);
	float mu = dot(dir, sun);
	float pr = rayleigh_phase(mu);
	float pm = mie_phase(mu);
	vec3 depth = vec3(0.0);
	vec3 sum_r = vec3(0.0);
	vec3 sum_m = vec3(0.0);
	for (int i = 0; i < VIEW_STEPS; i++) {
		vec3 p = origin + dir * (float(i) + 0.5) * step_len;
		vec3 d = densities(length(p) - planet_radius_m);
		depth += d * step_len;
		vec3 light = sun_transmittance(p, sun) * exp(-extinction(depth));
		sum_r += d.x * light * step_len;
		sum_m += d.y * light * step_len;
	}
	vec3 radiance = sun_irradiance * (rayleigh_beta * sum_r * pr + mie_scattering * turbidity * sum_m * pm);
	vec3 view_t = exp(-extinction(depth));
	// A ray that meets the ground also sees the lit land through the air.
	if (to_ground > 0.0) {
		vec3 hit = origin + dir * len;
		float lambert = max(dot(normalize(hit), sun), 0.0);
		radiance += view_t * ground_albedo / PI * sun_irradiance * sun_transmittance(hit, sun) * lambert;
	}
	return vec4(radiance, dot(view_t, vec3(0.3333)));
}

float hash(vec2 p) {
	vec3 p3 = fract(vec3(p.xyx) * 0.1031);
	p3 += dot(p3, p3.yzx + 33.33);
	return fract((p3.x + p3.y) * p3.z);
}

float value_noise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
}

float fbm(vec2 p) {
	float sum = 0.0;
	float amp = 0.5;
	mat2 rot = mat2(vec2(0.8, 0.6), vec2(-0.6, 0.8));
	for (int i = 0; i < 5; i++) {
		sum += amp * value_noise(p);
		p = rot * p * 2.03;
		amp *= 0.5;
	}
	return sum;
}

void sky() {
	vec3 dir = normalize(EYEDIR);
	vec3 sun = normalize(LIGHT0_DIRECTION);
	vec3 sun_irradiance = vec3(PI * sun_energy_top);
	if (AT_QUARTER_RES_PASS || AT_CUBEMAP_PASS) {
		// The smooth part: scattered light (and transmittance in alpha for the full pass).
		COLOR = scatter(dir, sun, sun_irradiance).rgb;
		ALPHA = 1.0;
	} else {
		vec3 col = QUARTER_RES_COLOR.rgb;
		vec3 origin = vec3(0.0, planet_radius_m + viewer_altitude_m, 0.0);
		vec3 sun_t = sun_transmittance(origin, sun);
		// Clouds: a flat layer, lit by the transmitted sun and the sky's own colour.
		if (dir.y > 0.01 && cloud_cover > 0.0) {
			vec2 uv = dir.xz / (dir.y + 0.12) * cloud_scale;
			float density = fbm(uv);
			float cover = smoothstep(1.0 - cloud_cover, 1.0 - cloud_cover + 0.35, density);
			float lit = clamp(0.55 + (fbm(uv + sun.xz * 0.12) - density) * 2.5, 0.0, 1.0);
			vec3 cloud = cloud_albedo / PI * sun_irradiance * sun_t * (0.25 + 0.75 * lit) * max(sun.y + 0.1, 0.05) + col * 0.6;
			col = mix(col, cloud, cover * smoothstep(0.01, 0.15, dir.y));
		}
		// Sun disc with limb darkening, dimmed by the air in front of it.
		float angle = degrees(acos(clamp(dot(dir, sun), -1.0, 1.0)));
		float r = clamp(angle / (sun_disc_deg * 0.5), 0.0, 1.0);
		float disc = (1.0 - smoothstep(0.6, 1.0, r)) * (0.6 + 0.4 * sqrt(max(1.0 - r * r, 0.0)));
		// The glow (core and glare) widens with the sun's height: less air in the way, a bigger glow.
		float bloom = mix(1.0, sun_bloom_high_scale, smoothstep(sin(radians(sun_bloom_low_deg)), sin(radians(sun_bloom_high_deg)), sun.y));
		float core = sun_core_gain * exp(-pow(angle / (sun_core_deg * bloom), 2.0));
		float glare = sun_glare_gain * exp(-pow(angle / (sun_glare_deg * bloom), 2.0));
		float haze = sun_halo_gain * exp(-angle / sun_halo_deg) + sun_aureole_gain * exp(-angle / sun_aureole_deg);
		// The disc is never brighter than the core round it, so the bloom hides it entirely (it
		// reads as one blown-out glow, as through a camera, not as a hard white ball).
		float hidden_disc = max(disc * sun_core_gain * step(0.0, dir.y + 0.01) - core, 0.0);
		vec3 around = core * sun_core_tint + hidden_disc * sun_core_tint + (glare + haze) * sun_glare_tint;
		col += around * sun_t * sun_irradiance * sun_disc_gain;
		COLOR = col;
	}
}

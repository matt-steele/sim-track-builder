// Procedural detail for the .stbg ground shader (terrain.gdshader): value noise with analytic
// derivatives, a surface relief built from it (bumps, gullies and strata ledges) that bends the
// normal with no normal map, tangents or UVs, and texture sampling that hides the tile repeat.
// Every octave fades out where its cells shrink under a pixel, so distant ground keeps the
// coarse octaves without shimmer. Included by terrain.gdshader; it declares no uniforms itself.

// Integer hash of a lattice point to [0, 1). An integer hash stays well distributed at large world
// coordinates, where a float `fract(sin())`-style hash loses precision and turns blocky.
float relief_hash(vec2 cell) {
	uvec2 q = uvec2(ivec2(cell)) * uvec2(1597334673u, 3812015801u);
	uint n = (q.x ^ q.y) * 1597334673u;
	return float(n) * (1.0 / 4294967295.0);
}

// Value noise in [0, 1] at `p` (in cells) with its gradient: returns (value, d/dp.x, d/dp.y).
vec3 relief_noised(vec2 p) {
	vec2 i = floor(p);
	vec2 f = p - i;
	vec2 u = f * f * (3.0 - 2.0 * f);
	vec2 du = 6.0 * f * (1.0 - f);
	float a = relief_hash(i);
	float b = relief_hash(i + vec2(1.0, 0.0));
	float c = relief_hash(i + vec2(0.0, 1.0));
	float d = relief_hash(i + vec2(1.0, 1.0));
	float k = a - b - c + d;
	return vec3(a + (b - a) * u.x + (c - a) * u.y + k * u.x * u.y,
			du * (vec2(b - a, c - a) + k * u.yx));
}

// How much of an octave with cells of `cell_m` shows when a pixel spans `footprint_m`: 1 while a
// cell covers several pixels, 0 once it is under about one.
float relief_octave_fade(float footprint_m, float cell_m) {
	return 1.0 - smoothstep(0.45, 1.3, footprint_m / cell_m);
}

// Number of relief octaves; each is `RELIEF_LACUNARITY` times coarser than the one before.
const int RELIEF_OCTAVES = 4;
const float RELIEF_LACUNARITY = 4.0;
// Gullies: cells are this many times taller than wide, so the ridges run down the slope.
const float GULLY_STRETCH = 6.0;
// A gully cell's width, in units of the finest relief cell, and its weight against the averaged bumps
// (a ridged crease is twice as steep as a bump of the same cell).
const float GULLY_CELL_SCALE = 6.0;
const float GULLY_GAIN = 0.5;

// Relief height (in metres) on one projection plane at plane coordinates `q` (metres; q.y is height
// on the vertical planes), with its gradient in plane coordinates: returns (h, dh/dq.x, dh/dq.y).
// `cell_m` is the finest octave, `footprint_m` the pixel size there, `gully` the share of ridged,
// vertically stretched noise that carves runnels (0 on the ground plane).
vec3 relief_plane(vec2 q, float cell_m, float footprint_m, float gully) {
	vec3 sum = vec3(0.0);
	float cell = cell_m;
	float shown = 0.0;
	// Each octave is rotated against the last so no lattice direction shows.
	mat2 rot = mat2(1.0);
	const mat2 OCTAVE_ROTATION = mat2(vec2(0.8, 0.6), vec2(-0.6, 0.8));
	// Bumps: amplitude grows with the cell, so every octave leans the normal about as much.
	for (int k = 0; k < RELIEF_OCTAVES; k++) {
		float fade = relief_octave_fade(footprint_m, cell);
		if (fade > 0.0) {
			vec3 n = relief_noised(rot * q / cell + float(k) * 17.17);
			// Back from rotated cell units to plane metres: the gradient turns with the transpose.
			sum += vec3((n.x - 0.5) * cell, transpose(rot) * n.yz) * fade;
			shown += fade;
		}
		rot = OCTAVE_ROTATION * rot;
		cell *= RELIEF_LACUNARITY;
	}
	// Average the octaves that show, so far ground (coarse octaves only) leans as much as near ground.
	sum /= max(shown, 1.0);
	// Gullies: ridged noise (1 - |2n - 1|) whose cells are tall, so the creases run downhill.
	if (gully > 0.0) {
		vec2 gcell = vec2(cell_m * GULLY_CELL_SCALE, cell_m * GULLY_CELL_SCALE * GULLY_STRETCH);
		float fade = relief_octave_fade(footprint_m, gcell.x);
		if (fade > 0.0) {
			vec3 n = relief_noised(q / gcell + 5.3);
			float s = sign(n.x - 0.5);
			// Height of the crease and its gradient back in plane metres (chain rule on q / gcell).
			vec2 grad = -2.0 * s * n.yz / gcell * gcell.x;
			sum += vec3((1.0 - abs(2.0 * n.x - 1.0) - 0.5) * gcell.x, grad) * fade * gully * GULLY_GAIN;
		}
	}
	return sum;
}

// Strata ledges at one band period: harder layers stand out from the face for part of each
// period. `t` is height in periods (already warped), `dt` its world gradient. Returns
// (h, world gradient) with h in metres.
vec4 strata_ledge(float t, vec3 dt, float period_m) {
	float s = fract(t);
	// Ledge profile: rises quickly at the base of a layer, holds, and erodes back near the top.
	float rise = smoothstep(0.0, 0.18, s);
	float fall = 1.0 - smoothstep(0.55, 0.8, s);
	float d_rise = (s < 0.18) ? 6.0 * (s / 0.18) * (1.0 - s / 0.18) / 0.18 : 0.0;
	float x = clamp((s - 0.55) / 0.25, 0.0, 1.0);
	float d_fall = -6.0 * x * (1.0 - x) / 0.25;
	float h = rise * fall;
	float dh = d_rise * fall + rise * d_fall;
	// Scale to metres: a ledge stands out a fraction of its period from the face.
	const float LEDGE_DEPTH = 0.12;
	return vec4(h * period_m * LEDGE_DEPTH, dt * dh * period_m * LEDGE_DEPTH);
}

// `n` bent by a relief whose world-space height gradient is `grad`: the tangential part of the
// gradient tilts the normal away from rising ground. `strength` 0 leaves `n` as it was.
vec3 relief_normal(vec3 n, vec3 grad, float strength) {
	vec3 tangential = grad - dot(grad, n) * n;
	return normalize(n - tangential * strength);
}

// Texture sample that hides the tile repeat: two reads at offsets picked by a smooth noise
// index, blended across the switch (after Inigo Quilez's "texture repetition" technique). The
// mip level comes from the unshifted coordinates, so the blend makes no seams.
vec3 untiled_sample(sampler2D tex, vec2 uv) {
	vec2 dx = dFdx(uv);
	vec2 dy = dFdy(uv);
	// Index field: changes about once per 1/REPEAT_INDEX_SCALE tiles.
	const float REPEAT_INDEX_SCALE = 0.11;
	const float REPEAT_INDEX_LEVELS = 8.0;
	float l = relief_noised(uv * REPEAT_INDEX_SCALE).x * REPEAT_INDEX_LEVELS;
	float ia = floor(l);
	float f = l - ia;
	vec2 off_a = sin(vec2(3.0, 7.0) * ia);
	vec2 off_b = sin(vec2(3.0, 7.0) * (ia + 1.0));
	vec3 a = textureGrad(tex, uv + off_a, dx, dy).rgb;
	vec3 b = textureGrad(tex, uv + off_b, dx, dy).rgb;
	// Bias the blend by the colour difference so the switch follows texture features, not a line.
	vec3 diff = a - b;
	return mix(a, b, smoothstep(0.2, 0.8, f - 0.1 * (diff.r + diff.g + diff.b)));
}

// Dark dots of scrub across the ground, for distances where the scattered plants are no longer drawn:
// at most one dot per cell of `cell_m` at a jittered spot. Plants grow in loose stands, so a slow noise
// gathers the dots into patches (`density` is the mean share of cells with a plant), and each dot is
// ragged, soft-edged and of its own darkness. Returns the coverage in [0, 1]; once a cell is under a
// pixel it returns the mean, so far hills take an even, darker tone instead of sparkling.
float scrub_speckle(vec2 xz, float cell_m, float density, float footprint_m) {
	const float DOT_RADIUS = 0.3;
	// Stands: patch size in cells, and how ragged a dot's outline is (in cells).
	const float STAND_CELLS = 14.0;
	const float RAGGED = 0.12;
	const float SOFT_EDGE = 0.06;
	vec2 p = xz / cell_m;
	vec2 cell = floor(p);
	float stand = smoothstep(0.25, 0.75, relief_noised(p / STAND_CELLS).x);
	float present = step(relief_hash(cell + 41.0), density * 2.0 * stand);
	vec2 centre = cell + 0.5 + (vec2(relief_hash(cell + 7.0), relief_hash(cell + 13.0)) - 0.5) * (1.0 - 2.0 * DOT_RADIUS);
	float size = DOT_RADIUS * (0.5 + 0.8 * relief_hash(cell + 29.0));
	float aa = max(footprint_m / cell_m, 0.001);
	float ragged = (relief_noised(p * 4.0).x - 0.5) * RAGGED;
	float edge = aa + SOFT_EDGE;
	float shade = 0.55 + 0.45 * relief_hash(cell + 53.0);
	float dot_cov = present * shade * (1.0 - smoothstep(size - edge, size + edge, length(p - centre) + ragged));
	// Mean coverage: plant share times mean dot area times mean shade.
	float mean_cov = density * PI * DOT_RADIUS * DOT_RADIUS * 0.85 * 0.775;
	return mix(dot_cov, mean_cov, smoothstep(0.3, 1.0, aa));
}

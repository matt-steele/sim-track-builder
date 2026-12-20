// Foliage card shader (env-3, Forest): textured, alpha-cut tree and shrub cards with wind sway
// that grows with height, a per-instance tone so no two trees match, light shining through the
// leaves when the sun is behind them, and soft card edges under multisampling. Every value is a
// uniform, set from the manifest material's `params`, so a preset tunes it with no code change.
// The defaults give a calm, natural look; set `wind_strength_m` to 0 for still air.
shader_type spatial;
render_mode cull_disabled, diffuse_burley, specular_disabled;

// The card's colour map (straight RGBA: the alpha cuts the leaf shapes out).
uniform sampler2D albedo_map : source_color, filter_linear_mipmap, repeat_disable;
// Alpha below this is cut away, 0 to 1.
uniform float alpha_cutoff : hint_range(0.0, 1.0) = 0.5;
// Tip sway of a 20 m tree, metres (0 is still air); shorter plants sway less.
uniform float wind_strength_m = 0.18;
// Sway speed, radians per second.
uniform float wind_speed = 1.1;
// Wavelength of the gusts across the ground, metres.
uniform float wind_wavelength_m = 40.0;
// The height at which sway reaches its full strength, metres.
uniform float wind_reference_height_m = 20.0;
// Brightness spread between trees, 0 to 1 (0.15 means plus or minus 15 per cent).
uniform float tone_variation : hint_range(0.0, 1.0) = 0.18;
// How far a tree's colour may lean toward yellow-green or blue-green, 0 to 1.
uniform float hue_variation : hint_range(0.0, 1.0) = 0.12;
// How much darker the lower crown is than the top, 0 to 1 (leaves in shade).
uniform float lower_crown_shade : hint_range(0.0, 1.0) = 0.35;
// Height over which the shading from the lower crown fades out, metres.
uniform float shade_height_m = 12.0;
// Light that shines through leaves when the sun is behind them, 0 to 1.
uniform float translucency : hint_range(0.0, 1.0) = 0.55;
// How far leaf normals lean to straight up (0 card normal, 1 up): a cloud of leaves is lit like a
// rounded crown, not like flat cards turned away from the sun.
uniform float normal_up_bias : hint_range(0.0, 1.0) = 0.55;
// Brightness gain and greening of the colour map (library leaf maps are dark olive).
uniform float leaf_gain : hint_range(0.25, 4.0) = 1.0;
uniform float leaf_greening : hint_range(0.0, 1.0) = 0.0;
// A colour multiplier on the card texture, set per environment by `lighting.foliage.albedo_tint`
// (white leaves the texture as authored; above 1 lifts leaves that read too dark).
uniform vec3 albedo_tint = vec3(1.0);
// A card seen edge-on fades out between these facings (|cos| of the view to the card): a plane
// seen almost side-on drew as stray dark specks, the top-view planes of far trees most of all.
// The crossed side cards cover each other, so a tree never fades away.
uniform float edge_fade_start : hint_range(0.0, 1.0) = 0.08;
uniform float edge_fade_end : hint_range(0.0, 1.0) = 0.25;
// The same for a card's top-view plane (normal near vertical), which only helps from above: from
// a driver's eye it showed as a flat plate through the crown, so it fades in only well above it.
uniform float top_fade_start : hint_range(0.0, 1.0) = 0.6;
uniform float top_fade_end : hint_range(0.0, 1.0) = 0.85;
// Overall roughness of the leaves.
uniform float roughness : hint_range(0.0, 1.0) = 0.95;

varying float crown_height;
varying float tone;
varying float hue;

// A repeatable number in 0 to 1 from a position, so one tree always has the same tone.
float hash21(vec2 p) {
	p = fract(p * vec2(123.34, 456.21));
	p += dot(p, p + 45.32);
	return fract(p.x * p.y);
}

void vertex() {
	// The tree's own tone comes from where its root stands in the world.
	vec3 root = MODEL_MATRIX[3].xyz;
	tone = hash21(root.xz * 0.37) * 2.0 - 1.0;
	hue = hash21(root.zx * 0.53 + 7.1) * 2.0 - 1.0;
	crown_height = max(VERTEX.y, 0.0);
	// Gusts travel across the ground: the phase comes from the root's place in the world.
	float phase = (root.x + root.z * 0.6) * 6.2831853 / max(wind_wavelength_m, 0.1) + TIME * wind_speed;
	// The tip bends most (squared in height) and a taller tree bends further.
	float h = crown_height / max(wind_reference_height_m, 0.1);
	float bend = h * h * wind_strength_m;
	VERTEX.x += sin(phase) * bend;
	VERTEX.z += cos(phase * 0.7) * bend * 0.6;
}

void fragment() {
	vec4 card = texture(albedo_map, UV);
	// Mipmapping thins alpha with distance, which turns far trees to dust; keep their weight.
	vec2 texels = UV * vec2(textureSize(albedo_map, 0));
	float lod = max(0.0, 0.5 * log2(max(dot(dFdx(texels), dFdx(texels)), dot(dFdy(texels), dFdy(texels)))));
	// The card plane's own normal from the surface's slope (the mesh normals point up for lighting),
	// how squarely it faces the eye, and whether it is a top-view plane (1) or a side card (0).
	vec3 plane = normalize(cross(dFdx(VERTEX), dFdy(VERTEX)));
	float facing = abs(dot(plane, VIEW));
	float plane_up = step(0.9, abs((INV_VIEW_MATRIX * vec4(plane, 0.0)).y));
	float fade_start = mix(edge_fade_start, top_fade_start, plane_up);
	float fade_end = mix(edge_fade_end, top_fade_end, plane_up);
	float alpha = card.a * (1.0 + 0.25 * lod) * smoothstep(fade_start, fade_end, facing);
	ALPHA = alpha;
	ALPHA_SCISSOR_THRESHOLD = alpha_cutoff;
	// No alpha-to-coverage edge: it needs MSAA, and with it the cards went to the transparent pass.

	// Tone and hue differ per tree; the lower crown sits in shade.
	vec3 colour = card.rgb * albedo_tint * leaf_gain * (1.0 + tone * tone_variation);
	colour = mix(colour, colour * vec3(0.8, 1.15, 0.6), leaf_greening);
	colour = mix(colour, colour * vec3(1.12, 1.0, 0.82), max(hue, 0.0) * hue_variation * 2.0);
	colour = mix(colour, colour * vec3(0.9, 1.0, 0.96), max(-hue, 0.0) * hue_variation * 2.0);
	float shade = 1.0 - lower_crown_shade * (1.0 - smoothstep(0.0, shade_height_m, crown_height));
	ALBEDO = colour * shade;
	ROUGHNESS = roughness;
	// Leaves are matte: no sky reflection (it paints blue patches on shaded needles).
	SPECULAR = 0.0;
	// Backlight: leaves are thin, so the sun shows through them.
	BACKLIGHT = ALBEDO * translucency;
	// Lean the normal toward world up (in view space) so the crown is lit as a volume.
	vec3 up_view = normalize((VIEW_MATRIX * vec4(0.0, 1.0, 0.0, 0.0)).xyz);
	NORMAL = normalize(mix(NORMAL, up_view, normal_up_bias));
}

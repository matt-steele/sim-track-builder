// Detail shader for a manifest material with a detail map (env-1): the road and the land.
// As AC's multilayer shader does, the base colour is sampled at the mesh UV and multiplied by
// a detail colour sampled at world X and Z, `detail_scale` repeats per metre, so asphalt
// grain stays the same size however long the road is. The detail normal map tiles over the UV.
shader_type spatial;
render_mode diffuse_burley;

uniform sampler2D albedo_map : source_color, hint_default_white, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D detail_map : source_color, hint_default_white, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D detail_normal_map : hint_normal, filter_linear_mipmap_anisotropic, repeat_enable;
uniform vec4 tint : source_color = vec4(1.0);
uniform float detail_scale = 0.1;
uniform float detail_magic = 1.0;
uniform float detail_normal_scale = 1.0;
uniform float use_detail_normal = 0.0;
// Brightest believable surface colour (luminance, linear): asphalt reflects 5 to 20 %, so a
// bleached road is scaled down to this and darker pixels are left alone.
uniform float albedo_ceiling : hint_range(0.05, 1.0) = 0.3;
// The polished road keeps its painted lines in the base colour's alpha (1 = paint drawn as it
// is, 0 = asphalt colour times the detail), as AC's multilayer road shader reads it.
uniform float alpha_is_paint = 0.0;
// Brightest paint (linear): fresh white line paint reflects about 70 %.
uniform float paint_ceiling : hint_range(0.05, 1.0) = 0.7;
// How far the detail colour is pulled to grey: the road's asphalt map is pinkish and would tint the lines and the road.
uniform float detail_desaturate : hint_range(0.0, 1.0) = 1.0;
// Tint on the unpainted road (neutral: under the physically based sky asphalt reads grey as it
// is). Specular is the dielectric default, so the road takes the sky's sheen at a grazing angle.
uniform vec3 warm_bias = vec3(1.0, 1.0, 1.0);
uniform float specular_value : hint_range(0.0, 1.0) = 0.4;
// Brightness gain on the asphalt grain: the library's detail maps are darker than worn asphalt
// (about 12 % reflectance), which turned the road near black.
uniform float asphalt_gain : hint_range(0.5, 4.0) = 1.5;
// How far the unpainted asphalt is pulled to grey: the baked road maps lean pink-brown, and under a
// warm low sun that read as a tan road. Worn asphalt is a near-neutral grey.
uniform float asphalt_desaturate : hint_range(0.0, 1.0) = 0.85;
uniform float roughness_value : hint_range(0.0, 1.0) = 0.8;
// Roughness kept at a grazing view, as a fraction: a worn road seen low along its length turns
// glossy (its grit hides in its own shadow), so a low sun glares off the tarmac ahead.
uniform float grazing_roughness : hint_range(0.0, 1.0) = 0.55;

// Sim feedback (STBG-26): rubber and wear laid down by driving, in track space (one texel per
// road-grid cell, along the lap by across the road), read at UV2. The maps repeat, so a closed lap's UV2
// can run past 1 across the start line (STBG-29). A strength of 0 leaves the road as the package made it.
uniform sampler2D rubber_map : filter_linear, repeat_enable, hint_default_black;
uniform sampler2D wear_map : filter_linear, repeat_enable, hint_default_black;
uniform float rubber_strength : hint_range(0.0, 1.0) = 0.0;
uniform float wear_strength : hint_range(0.0, 1.0) = 0.0;
// Rubber darkens the asphalt to this share of its colour at full coverage; wear lightens it by this much.
uniform float rubber_darken : hint_range(0.0, 1.0) = 0.55;
uniform float wear_lighten : hint_range(0.0, 1.0) = 0.25;

varying vec3 world_position;

void vertex() {
	world_position = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

void fragment() {
	vec4 sampled = texture(albedo_map, UV);
	vec3 base = sampled.rgb * tint.rgb;
	vec3 detail = texture(detail_map, world_position.xz * detail_scale).rgb;
	detail = mix(detail, vec3(dot(detail, vec3(0.2126, 0.7152, 0.0722))), detail_desaturate);
	vec3 colour = base * detail * detail_magic * mix(1.0, asphalt_gain, alpha_is_paint);
	float luminance = dot(colour, vec3(0.2126, 0.7152, 0.0722));
	vec3 asphalt = colour * min(1.0, albedo_ceiling / max(luminance, 0.0001));
	asphalt = mix(asphalt, vec3(dot(asphalt, vec3(0.2126, 0.7152, 0.0722))), asphalt_desaturate * alpha_is_paint);
	// Driving leaves its mark on bare asphalt: rubber darkens it, wear bleaches it.
	float rubber = texture(rubber_map, UV2).r * rubber_strength;
	float wear = texture(wear_map, UV2).r * wear_strength;
	asphalt = mix(asphalt, asphalt * (1.0 - rubber_darken), rubber);
	asphalt = mix(asphalt, asphalt + vec3(wear_lighten), wear);
	// Paint, where the alpha says so, shows its own colour with the asphalt grain through it.
	float paint_luminance = dot(base, vec3(0.2126, 0.7152, 0.0722));
	vec3 paint = base * min(1.0, paint_ceiling / max(paint_luminance, 0.0001)) * mix(1.0, detail.g * 2.0, 0.3);
	vec3 warmed = mix(vec3(1.0), warm_bias, alpha_is_paint);
	ALBEDO = mix(asphalt * warmed, paint, sampled.a * alpha_is_paint);
	SPECULAR = specular_value;
	float grazing = pow(1.0 - clamp(dot(NORMAL, VIEW), 0.0, 1.0), 5.0);
	ROUGHNESS = roughness_value * mix(1.0, grazing_roughness, grazing);
	if (use_detail_normal > 0.5) {
		NORMAL_MAP = texture(detail_normal_map, UV * detail_normal_scale).rgb;
	}
}

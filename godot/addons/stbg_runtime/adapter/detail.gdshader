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
uniform float roughness_value : hint_range(0.0, 1.0) = 0.9;

varying vec3 world_position;

void vertex() {
	world_position = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

void fragment() {
	vec3 base = texture(albedo_map, UV).rgb * tint.rgb;
	vec3 detail = texture(detail_map, world_position.xz * detail_scale).rgb;
	vec3 colour = base * detail * detail_magic;
	float luminance = dot(colour, vec3(0.2126, 0.7152, 0.0722));
	ALBEDO = colour * min(1.0, albedo_ceiling / max(luminance, 0.0001));
	ROUGHNESS = roughness_value;
	if (use_detail_normal > 0.5) {
		NORMAL_MAP = texture(detail_normal_map, UV * detail_normal_scale).rgb;
	}
}

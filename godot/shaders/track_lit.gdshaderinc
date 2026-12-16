// The lit family (T-057, T-165): ksPerPixel and its variants, ksFlags, ksTree,
// ksGrass and any AC shader we do not know. As AC's MultiMap shaders do, the
// detail map (and NMDetail's detail normal map) applies where the diffuse alpha is
// low: alpha 1 shows the diffuse alone. A variant file defines TRACK_ALPHA_CUTOUT
// or TRACK_ALPHA_BLEND (or neither, for opaque) before including this.
#include "res://shaders/track_common.gdshaderinc"

// Blend alpha (ksPerPixelAlpha), the MultiMap detail switch and tiling, and how
// strongly NMDetail's detail normal map bends the surface.
uniform float ks_alpha = 1.0;
uniform float use_detail = 0.0;
uniform float detail_uv_multiplier = 1.0;
uniform float detail_normal_blend = 0.0;
// 1 when the material binds a normal map, and a detail normal map.
uniform float use_normal_map = 0.0;
uniform float use_detail_normal_map = 0.0;

// Unbound textures read as neutral: white colour, flat normal, full maps.
uniform sampler2D tx_diffuse : source_color, hint_default_white, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D tx_normal : hint_normal, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D tx_maps : hint_default_white, filter_linear_mipmap, repeat_enable;
uniform sampler2D tx_detail : source_color, hint_default_white, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D tx_normal_detail : hint_normal, filter_linear_mipmap_anisotropic, repeat_enable;

void fragment() {
	// Step 1: how much detail shows here: none unless switched on, then by low alpha.
	vec4 base = texture(tx_diffuse, UV);
	vec2 detail_uv = UV * detail_uv_multiplier;
	float detail_weight = clamp(use_detail, 0.0, 1.0) * (1.0 - base.a);
	vec3 albedo = mix(base.rgb, base.rgb * texture(tx_detail, detail_uv).rgb, detail_weight);
	// Step 2: txMaps red scales the highlight, green its sharpness.
	vec4 maps = texture(tx_maps, UV);
	spec_strength = ks_specular * maps.r;
	gloss_mask = maps.g;
	// Step 3: the normal map, then the detail normal blended over it.
	if (use_normal_map > 0.5 || use_detail_normal_map > 0.5) {
		vec3 normal = use_normal_map > 0.5 ? unpack_normal(texture(tx_normal, UV).rgb) : vec3(0.0, 0.0, 1.0);
		if (use_detail_normal_map > 0.5) {
			vec3 detail_normal = unpack_normal(texture(tx_normal_detail, detail_uv).rgb);
			normal = mix(normal, detail_normal, detail_normal_blend * detail_weight);
		}
		NORMAL_MAP = pack_normal(normal);
	}
	ALBEDO = albedo;
	AO = ambient_factor();
	AO_LIGHT_AFFECT = 0.0;
	EMISSION = ks_emissive * ALBEDO;
	SPECULAR = fresnel_amount(NORMAL, VIEW);
#if defined(TRACK_ALPHA_CUTOUT)
	ALPHA = base.a;
	ALPHA_SCISSOR_THRESHOLD = ks_alpha_ref;
#elif defined(TRACK_ALPHA_BLEND)
	ALPHA = base.a * ks_alpha;
#endif
}

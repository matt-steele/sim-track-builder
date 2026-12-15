// The lit family (T-057): ksPerPixel and its variants, ksFlags, ksTree, ksGrass and
// any AC shader we do not know. A variant file defines TRACK_ALPHA_CUTOUT or
// TRACK_ALPHA_BLEND (or neither, for opaque) before including this.
#include "res://shaders/track_common.gdshaderinc"

// Blend alpha (ksPerPixelAlpha), and the MultiMap detail switch and tiling.
uniform float ks_alpha = 1.0;
uniform float use_detail = 0.0;
uniform float detail_uv_multiplier = 1.0;
// 1 when the material binds a normal map.
uniform float use_normal_map = 0.0;

// Unbound textures read as neutral: white colour, flat normal, full maps.
uniform sampler2D tx_diffuse : source_color, hint_default_white, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D tx_normal : hint_normal, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D tx_maps : hint_default_white, filter_linear_mipmap, repeat_enable;
uniform sampler2D tx_detail : source_color, hint_default_white, filter_linear_mipmap_anisotropic, repeat_enable;

void fragment() {
	// Base colour, times the detail map where the material turns it on.
	vec4 base = texture(tx_diffuse, UV);
	vec3 detail = texture(tx_detail, UV * detail_uv_multiplier).rgb;
	vec3 albedo = base.rgb * mix(vec3(1.0), detail, clamp(use_detail, 0.0, 1.0));
	// txMaps: red scales the highlight, green its sharpness.
	vec4 maps = texture(tx_maps, UV);
	spec_mask = maps.r;
	gloss_mask = maps.g;
	if (use_normal_map > 0.5) {
		NORMAL_MAP = texture(tx_normal, UV).rgb;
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

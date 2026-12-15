// The multilayer family (T-057): ksMultilayer*. Four tiled detail layers are mixed
// by the mask's channels and multiplied over the base colour. A variant file
// defines TRACK_ALPHA_CUTOUT or TRACK_ALPHA_BLEND (or neither) before including this.
#include "res://shaders/track_common.gdshaderinc"

// Each layer's tiling (multR..multA), and the brightness of the mix (magicMult).
uniform float mult_r = 1.0;
uniform float mult_g = 1.0;
uniform float mult_b = 1.0;
uniform float mult_a = 1.0;
uniform float magic_mult = 1.0;

// Mask weights below this sum count as "no mask", and the layers are left out.
const float MIN_MASK_WEIGHT = 0.0001;

uniform sampler2D tx_diffuse : source_color, hint_default_white, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D tx_mask : hint_default_black, filter_linear_mipmap, repeat_enable;
uniform sampler2D tx_detail_r : source_color, hint_default_white, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D tx_detail_g : source_color, hint_default_white, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D tx_detail_b : source_color, hint_default_white, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D tx_detail_a : source_color, hint_default_white, filter_linear_mipmap_anisotropic, repeat_enable;

void fragment() {
	// The four layers, each at its own tiling, weighted by the mask.
	vec4 mask = texture(tx_mask, UV);
	vec3 layers = mask.r * texture(tx_detail_r, UV * mult_r).rgb
		+ mask.g * texture(tx_detail_g, UV * mult_g).rgb
		+ mask.b * texture(tx_detail_b, UV * mult_b).rgb
		+ mask.a * texture(tx_detail_a, UV * mult_a).rgb;
	float weight = mask.r + mask.g + mask.b + mask.a;
	vec3 detail = weight > MIN_MASK_WEIGHT ? layers / weight : vec3(1.0);
	vec4 base = texture(tx_diffuse, UV);
	spec_mask = 1.0;
	gloss_mask = 1.0;
	ALBEDO = base.rgb * detail * magic_mult;
	AO = ambient_factor();
	AO_LIGHT_AFFECT = 0.0;
	EMISSION = ks_emissive * ALBEDO;
	SPECULAR = fresnel_amount(NORMAL, VIEW);
#if defined(TRACK_ALPHA_CUTOUT)
	ALPHA = base.a;
	ALPHA_SCISSOR_THRESHOLD = ks_alpha_ref;
#elif defined(TRACK_ALPHA_BLEND)
	ALPHA = base.a;
#endif
}

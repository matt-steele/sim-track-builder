// The multilayer family (T-057, T-165): ksMultilayer*. As AC's own shader does,
// the four detail textures are sampled at world X and Z times multR..multA (repeats
// per metre), weighted by the mask's channels (not normalised), and multiply the
// base colour, which is sampled at the mesh UV. ksMultilayer_fresnel_nm adds a
// detail normal map at UV times detailNMMult and a fresnel sun highlight.
// A variant file defines TRACK_ALPHA_CUTOUT or TRACK_ALPHA_BLEND (or neither)
// before including this.
#include "res://shaders/track_common.gdshaderinc"

// Each layer's repeats per metre (multR..multA), and the brightness of the mix (magicMult).
uniform float mult_r = 1.0;
uniform float mult_g = 1.0;
uniform float mult_b = 1.0;
uniform float mult_a = 1.0;
uniform float magic_mult = 1.0;
// Detail normal map tiling of the mesh UV, and the fresnel highlight's strength.
uniform float detail_nm_mult = 0.0;
uniform float tarmac_specular_multiplier = 1.0;
// 1 when txDetailNM is bound, and for ksMultilayer_fresnel* shaders.
uniform float use_detail_normal_map = 0.0;
uniform float use_fresnel_specular = 0.0;

// The land's site photo (T-218, T-241): when plan_macro_size is above 0 the base colour and the mask are read
// at the world position over the square starting at plan_macro_origin (world X and Z,
// metres) and plan_macro_size metres wide, as the export lays the land's colour map out.
// The preview's ground tiles have their own UV, so they cannot say where the photo goes.
uniform vec2 plan_macro_origin = vec2(0.0);
uniform float plan_macro_size = 0.0;

uniform sampler2D tx_diffuse : source_color, hint_default_white, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D tx_mask : hint_default_black, filter_linear_mipmap, repeat_enable;
uniform sampler2D tx_detail_r : source_color, hint_default_white, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D tx_detail_g : source_color, hint_default_white, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D tx_detail_b : source_color, hint_default_white, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D tx_detail_a : source_color, hint_default_white, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D tx_detail_nm : hint_normal, filter_linear_mipmap_anisotropic, repeat_enable;

// World position of the fragment: AC tiles the detail layers in world space.
varying vec3 world_position;

void vertex() {
	world_position = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

// AC's fresnel highlight strength (ksMultilayer_fresnel_nm), before the base alpha.
float fresnel_specular(vec3 normal, vec3 view) {
	float facing = 1.0 - clamp(dot(normal, view), 0.0, 1.0);
	float amount = tarmac_specular_multiplier * pow(facing, max(fresnel_exp, 0.0)) + fresnel_c;
	return clamp(min(amount, fresnel_max_level), 0.0, 1.0);
}

void fragment() {
	// The four layers, each at its own world tiling, weighted by the mask.
	vec2 ground = world_position.xz;
	// The mask lies over the land's square like the base colour does (T-241).
	vec2 macro_uv = plan_macro_size > 0.0 ? (ground - plan_macro_origin) / plan_macro_size : UV;
	vec4 mask = texture(tx_mask, macro_uv);
	vec4 combined = mask.r * texture(tx_detail_r, ground * mult_r)
		+ mask.g * texture(tx_detail_g, ground * mult_g)
		+ mask.b * texture(tx_detail_b, ground * mult_b)
		+ mask.a * texture(tx_detail_a, ground * mult_a);
	vec4 base = texture(tx_diffuse, macro_uv);
	vec4 colour = base * combined * magic_mult;
	if (use_detail_normal_map > 0.5) {
		NORMAL_MAP = pack_normal(unpack_normal(texture(tx_detail_nm, UV * detail_nm_mult).rgb));
	}
	// The colour's alpha scales the highlight; the fresnel shaders replace ksSpecular.
	float strength = use_fresnel_specular > 0.5 ? fresnel_specular(NORMAL, VIEW) : ks_specular;
	spec_strength = strength * colour.a;
	gloss_mask = 1.0;
	ALBEDO = colour.rgb;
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

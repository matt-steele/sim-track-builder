// Shared by every track shader (T-057): AC's per-pixel lighting model, fed the
// uniforms that stb-core::shading maps from a .kn5 material. The mapping and the
// maths are explained in docs/shaders/AC_MAPPING.md; keep the two in step.
//
// A variant file sets its render modes and alpha define, then includes a family
// body (track_lit.gdshaderinc or track_multilayer.gdshaderinc), which includes this.

// AC lighting factors: ambient, sun diffuse, sun specular strength and sharpness.
uniform float ks_ambient = 0.4;
uniform float ks_diffuse = 0.4;
uniform float ks_specular = 0.0;
uniform float ks_specular_exp = 10.0;
// Alpha test reference (cutout variants only).
uniform float ks_alpha_ref = 0.0;
// Emissive colour, multiplied by the albedo.
uniform vec3 ks_emissive : source_color = vec3(0.0);
// Fresnel sky reflection: base, falloff exponent and cap (0 turns it off).
uniform float fresnel_c = 0.0;
uniform float fresnel_exp = 1.0;
uniform float fresnel_max_level = 0.0;

// Smallest specular exponent used, so pow() never sees zero.
const float MIN_SPECULAR_EXP = 1.0;

// Per-pixel sun highlight strength and sharpness multiplier, set by the family
// body and read in light(). The lit family uses ksSpecular times txMaps red (and
// txMaps green for sharpness); the multilayer family ksSpecular times the base
// colour's alpha, or AC's fresnel term for ksMultilayer_fresnel*.
varying float spec_strength;
varying float gloss_mask;

// Smallest length a blended tangent-space normal may have before it is normalised.
const float MIN_NORMAL_LENGTH = 0.0001;

// A tangent-space normal (-1..1) from a normal map texel (0..1).
vec3 unpack_normal(vec3 texel) {
	return texel * 2.0 - 1.0;
}

// The NORMAL_MAP value (0..1) for a tangent-space normal; a normal that blended
// away to nothing points straight out.
vec3 pack_normal(vec3 normal) {
	float len = length(normal);
	vec3 unit = len > MIN_NORMAL_LENGTH ? normal / len : vec3(0.0, 0.0, 1.0);
	return unit * 0.5 + 0.5;
}

// The fresnel reflection amount for a surface normal and view direction.
float fresnel_amount(vec3 normal, vec3 view) {
	float facing = 1.0 - clamp(dot(normal, view), 0.0, 1.0);
	float amount = fresnel_c + (1.0 - fresnel_c) * pow(facing, max(fresnel_exp, 0.0));
	return min(amount, fresnel_max_level);
}

// The AO value that scales ambient light by ksAmbient. The family bodies also set
// AO_LIGHT_AFFECT to 0, so AO leaves the sun alone.
float ambient_factor() {
	return clamp(ks_ambient, 0.0, 1.0);
}

void light() {
	// AC's sun: diffuse by N.L, specular by a Blinn-Phong highlight.
	float n_dot_l = max(dot(NORMAL, LIGHT), 0.0);
	vec3 sun = LIGHT_COLOR * ATTENUATION / PI;
	DIFFUSE_LIGHT += sun * ks_diffuse * n_dot_l;
	if (n_dot_l > 0.0) {
		vec3 half_vector = normalize(LIGHT + VIEW);
		float sharpness = max(ks_specular_exp * gloss_mask, MIN_SPECULAR_EXP);
		float highlight = pow(max(dot(NORMAL, half_vector), 0.0), sharpness);
		SPECULAR_LIGHT += sun * spec_strength * highlight;
	}
}

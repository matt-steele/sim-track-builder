## Engine calls that make the foliage card material (env-3, Forest): the shader that draws trees
## and shrubs from alpha-cut cards. Adapter layer: depends on no other add-on layer.
extends RefCounted

## The foliage card shader, whose uniforms a manifest material's params may set.
const FOLIAGE_SHADER_PATH := "res://addons/stbg_runtime/adapter/foliage_card.gdshader"
## The param keys a manifest material may set, which are also the shader's uniform names.
const FOLIAGE_PARAM_KEYS: Array[String] = [
	"alpha_cutoff", "wind_strength_m", "wind_speed", "wind_wavelength_m", "wind_reference_height_m",
	"tone_variation", "hue_variation", "lower_crown_shade", "shade_height_m", "translucency", "roughness",
	"normal_up_bias", "leaf_gain", "leaf_greening",
]
## The shader's colour-map uniform.
const ALBEDO_UNIFORM := "albedo_map"


## The material of a foliage card: `albedo` is its colour map; `params` holds optional shader
## settings (`FOLIAGE_PARAM_KEYS`); a key it lacks keeps the shader's default and an unknown key
## is ignored.
static func make_foliage_material(albedo: Texture2D, params: Dictionary = {}) -> Material:
	var material := ShaderMaterial.new()
	material.shader = load(FOLIAGE_SHADER_PATH)
	material.set_shader_parameter(ALBEDO_UNIFORM, albedo)
	for key in FOLIAGE_PARAM_KEYS:
		if params.has(key):
			material.set_shader_parameter(key, float(params[key]))
	return material

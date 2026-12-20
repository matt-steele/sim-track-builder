## The ground material of the .stbg runtime: a ShaderMaterial on `stbg_terrain.gdshader`
## (triplanar de-tiled ground, rock strata on slopes, horizon fade). Any numeric or colour
## parameter a manifest material carries that names one of the shader's uniforms is passed
## through, so a preset tunes the look with data and no code change.
## Adapter layer: depends on no other add-on layer.
extends RefCounted

## The shader file, relative to the project.
const SHADER_PATH := "res://addons/stbg_runtime/adapter/terrain.gdshader"
## A manifest material that carries this parameter asks for the ground shader (its tile size in metres).
const SELECT_PARAM := "tile_m"
## Shader uniform that takes the albedo map and the one that takes the tint colour.
const UNIFORM_ALBEDO := "albedo_tex"
const UNIFORM_TINT := "tint"
const UNIFORM_WATER_LEVEL := "water_level_m"
## A material with a detail texture draws it tiled, over its albedo as a whole-ground macro map read
## through the mesh's UVs: the map slot holding the detail, and the uniforms that take the macro.
const SLOT_DETAIL := "detail_albedo"
const UNIFORM_MACRO := "macro_tex"
const UNIFORM_USE_MACRO := "use_macro"
## The manifest parameter that carries the tint, and the one that maps to the roughness uniform.
const PARAM_TINT := "tint"
const PARAM_ROUGHNESS := "roughness"
const UNIFORM_ROUGHNESS := "roughness_value"
## Colour parameters are arrays of this many (RGB) or one more (RGBA) numbers.
const COLOUR_RGB := 3

## The shader, loaded once.
static var _shader: Shader


## True when a material with these `params` is drawn with the ground shader.
static func handles(params: Dictionary) -> bool:
	return params.has(SELECT_PARAM)


## A ShaderMaterial for `maps` (slot name to texture, `albedo` used) and `params`.
static func make(maps: Dictionary, params: Dictionary) -> ShaderMaterial:
	if _shader == null:
		_shader = load(SHADER_PATH) as Shader
	var material := ShaderMaterial.new()
	material.shader = _shader
	if maps.has(SLOT_DETAIL) and maps.has("albedo"):
		# The albedo is a macro map painted over the whole ground: never tile it (its texels would
		# repeat as squares); tile the seamless detail and lay the macro over it by UV.
		material.set_shader_parameter(UNIFORM_ALBEDO, maps[SLOT_DETAIL])
		material.set_shader_parameter(UNIFORM_MACRO, maps["albedo"])
		material.set_shader_parameter(UNIFORM_USE_MACRO, 1.0)
	elif maps.has("albedo"):
		material.set_shader_parameter(UNIFORM_ALBEDO, maps["albedo"])
	# Pass through every parameter that names a shader uniform; arrays become colours.
	var uniforms := _uniform_names()
	for key: String in params:
		var target := UNIFORM_ROUGHNESS if key == PARAM_ROUGHNESS else key
		if not uniforms.has(target):
			continue
		material.set_shader_parameter(target, shader_value(params[key]))
	return material


## Sets the waterline of `material` (a result of [method make]) to `level_m` world height, so the
## shader draws a sand band along the shore. Call it for each ground material once the water is placed.
static func set_waterline(material: ShaderMaterial, level_m: float) -> void:
	material.set_shader_parameter(UNIFORM_WATER_LEVEL, level_m)


## Names of the shader's uniforms.
static func _uniform_names() -> Dictionary:
	var names := {}
	for uniform: Dictionary in _shader.get_shader_uniform_list():
		names[uniform["name"]] = true
	return names


## A parameter value as a shader value: a 3 or 4 number array is a colour.
static func shader_value(value: Variant) -> Variant:
	if value is Array and value.size() >= COLOUR_RGB:
		var alpha: float = value[COLOUR_RGB] if value.size() > COLOUR_RGB else 1.0
		return Color(value[0], value[1], value[2], alpha)
	return value

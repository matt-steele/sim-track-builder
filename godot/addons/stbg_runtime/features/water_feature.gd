## Adds open water from the manifest's optional `lighting.water` block: a large wavy surface at
## a fixed height around the track (coasts, lagoons). Features layer.
extends RefCounted

const WaterAdapter := preload("res://addons/stbg_runtime/adapter/water_adapter.gd")
const TerrainMaterial := preload("res://addons/stbg_runtime/adapter/terrain_material.gd")

## Defaults for keys the block leaves out.
const DEFAULT_SIZE_M := 60000.0
const DEFAULT_SHALLOW := [0.10, 0.45, 0.50]
const DEFAULT_DEEP := [0.01, 0.12, 0.22]
## Ground-shader shore uniforms the block may set (the sand band beside the water).
const SHORE_KEYS := ["shore_band_m", "shore_colour", "wet_colour"]
## Shader parameters the block may set, by manifest key.
const PARAM_KEYS := ["normal_strength", "sun_glitter", "depth_fade_m", "wave_height_m", "wave_length_m", "wave_speed", "foam_width_m"]


## Adds a `Water` node under `root` and returns it, or null when the manifest has no water. The
## surface is centred on the middle of the chunks' bounds unless the block gives `centre`. Ground
## materials in `materials` (id to material, optional) get the waterline, so the shore turns to sand.
static func add(manifest: Dictionary, root: Node3D, materials: Dictionary = {}) -> Node3D:
	var water: Dictionary = manifest.get("lighting", {}).get("water", {})
	if water.is_empty():
		return null
	var centre: Array = water.get("centre", _chunks_centre(manifest))
	var shallow: Array = water.get("shallow_color", DEFAULT_SHALLOW)
	var deep: Array = water.get("deep_color", DEFAULT_DEEP)
	var params := {}
	for key: String in PARAM_KEYS:
		if water.has(key):
			params[key] = float(water[key])
	var node := WaterAdapter.make_water_node(float(centre[0]), float(centre[1]), float(water["level_m"]), float(water.get("size_m", DEFAULT_SIZE_M)), Color(shallow[0], shallow[1], shallow[2]), Color(deep[0], deep[1], deep[2]), params)
	root.add_child(node)
	apply_waterline(materials, float(water["level_m"]), _shore_params(water))
	return node


## Gives every ground-shader material in `materials` the waterline `level_m`; others are left alone.
## `shore` holds optional ground-shader shore uniforms (band width, sand and wet colours).
static func apply_waterline(materials: Dictionary, level_m: float, shore: Dictionary = {}) -> void:
	for id: Variant in materials:
		var material: Variant = materials[id]
		if material is ShaderMaterial and material.shader != null and material.shader.resource_path == TerrainMaterial.SHADER_PATH:
			TerrainMaterial.set_waterline(material, level_m)
			for key: String in shore:
				material.set_shader_parameter(key, shore[key])


## The shore keys of the water block as shader values: a number stays, an RGB array becomes a colour.
static func _shore_params(water: Dictionary) -> Dictionary:
	var shore := {}
	for key: String in SHORE_KEYS:
		if not water.has(key):
			continue
		var value: Variant = water[key]
		shore[key] = Color(value[0], value[1], value[2]) if value is Array else float(value)
	return shore


## The middle of the union of the chunk bounds as `[x, z]`, `[0, 0]` without chunks.
static func _chunks_centre(manifest: Dictionary) -> Array:
	var low := Vector2(INF, INF)
	var high := Vector2(-INF, -INF)
	for chunk: Dictionary in manifest.get("chunks", []):
		low = Vector2(minf(low.x, chunk["bounds_min"][0]), minf(low.y, chunk["bounds_min"][2]))
		high = Vector2(maxf(high.x, chunk["bounds_max"][0]), maxf(high.y, chunk["bounds_max"][2]))
	if low.x == INF:
		return [0.0, 0.0]
	return [(low.x + high.x) / 2.0, (low.y + high.y) / 2.0]

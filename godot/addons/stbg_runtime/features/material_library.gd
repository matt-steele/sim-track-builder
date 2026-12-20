## Builds every manifest material (materials as intent, STBG-FR-10) into an engine material.
## Features layer: decides what to build; the adapter does the engine calls.
extends RefCounted

const Adapter := preload("res://addons/stbg_runtime/adapter/engine_adapter.gd")
const TerrainMaterial := preload("res://addons/stbg_runtime/adapter/terrain_material.gd")
## The `lighting.ground` key naming the material classes drawn with the ground shader, and the
## tile size (metres) they get when the package gave none.
const KEY_SHADER_CLASSES := "shader_classes"
const GROUND_TILE_M := 8.0
const PackagePath := preload("res://addons/stbg_runtime/loader/package_path.gd")


## Returns material id to `Material` for every entry of `manifest["materials"]`. Textures
## are read from `folder`; a missing or unreadable one is added to `errors` and that slot
## is left empty so the rest of the track still loads.
static func build(manifest: Dictionary, folder: String, errors: Array[String]) -> Dictionary:
	var built := {}
	var shader_classes: Array = manifest.get("lighting", {}).get("ground", {}).get(KEY_SHADER_CLASSES, [])
	for entry: Dictionary in manifest["materials"]:
		var maps := _load_maps(entry.get("maps", {}), folder, errors)
		var params := _with_ground_shader(entry, shader_classes)
		# A decal is blended over the road; every other material follows its class.
		if String(entry["id"]).contains(Adapter.DECAL_ID_WORD):
			built[entry["id"]] = Adapter.make_decal_material(maps, params)
		else:
			built[entry["id"]] = Adapter.make_material(entry["class"], maps, params)
	return built


## `entry`'s params, plus the ground shader's tile size when its class is listed in `shader_classes`
## (and it does not carry one, nor an alpha cut-out), so the ground shader draws it.
static func _with_ground_shader(entry: Dictionary, shader_classes: Array) -> Dictionary:
	var params: Dictionary = entry.get("params", {})
	# Alpha-cut materials (scatter cards) need their cut-out, which the ground shader does not do.
	var cut_out := params.has(Adapter.PARAM_ALPHA_CUTOFF)
	if shader_classes.has(entry.get("class", "")) and not cut_out and not params.has(TerrainMaterial.SELECT_PARAM):
		params = params.duplicate()
		params[TerrainMaterial.SELECT_PARAM] = GROUND_TILE_M
	return params


## Loads each texture a material's `maps` names; returns slot to texture.
static func _load_maps(maps: Dictionary, folder: String, errors: Array[String]) -> Dictionary:
	var loaded := {}
	for slot: String in maps:
		var path := PackagePath.join(folder, maps[slot], errors)
		var texture := Adapter.load_texture(path, errors) if not path.is_empty() else null
		if texture != null:
			loaded[slot] = texture
	return loaded

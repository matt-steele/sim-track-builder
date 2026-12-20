## Builds every manifest material (materials as intent, STBG-FR-10) into an engine material.
## Features layer: decides what to build; the adapter does the engine calls.
extends RefCounted

const Adapter := preload("res://addons/stbg_runtime/adapter/engine_adapter.gd")
const PackagePath := preload("res://addons/stbg_runtime/loader/package_path.gd")


## Returns material id to `Material` for every entry of `manifest["materials"]`. Textures
## are read from `folder`; a missing or unreadable one is added to `errors` and that slot
## is left empty so the rest of the track still loads.
static func build(manifest: Dictionary, folder: String, errors: Array[String]) -> Dictionary:
	var built := {}
	for entry: Dictionary in manifest["materials"]:
		var maps := _load_maps(entry.get("maps", {}), folder, errors)
		var params: Dictionary = entry.get("params", {})
		# A decal is blended over the road; every other material follows its class.
		if String(entry["id"]).contains(Adapter.DECAL_ID_WORD):
			built[entry["id"]] = Adapter.make_decal_material(maps, params)
		else:
			built[entry["id"]] = Adapter.make_material(entry["class"], maps, params)
	return built


## Loads each texture a material's `maps` names; returns slot to texture.
static func _load_maps(maps: Dictionary, folder: String, errors: Array[String]) -> Dictionary:
	var loaded := {}
	for slot: String in maps:
		var path := PackagePath.join(folder, maps[slot], errors)
		var texture := Adapter.load_texture(path, errors) if not path.is_empty() else null
		if texture != null:
			loaded[slot] = texture
	return loaded

## Builds the ground from the manifest's `terrain` block (STBG-FR-11): a Terrain3D node when
## the extension is loaded, otherwise a collision-only heightmap body, from the same height,
## material, colour and hole maps. Features layer.
extends RefCounted

const EngineAdapter := preload("res://addons/stbg_runtime/adapter/engine_adapter.gd")
const PackagePath := preload("res://addons/stbg_runtime/loader/package_path.gd")
const TerrainMaps := preload("res://addons/stbg_runtime/loader/terrain_maps.gd")

## How the terrain was built, reported in the load statistics.
const MODE_NONE := "none"
const MODE_TERRAIN3D := "terrain3d"
const MODE_HEIGHTMAP := "heightmap"


## Adds the terrain under `root` and returns `{"mode": String, "samples": int, "holes": int, "node": Node3D or null}`. A manifest
## with no terrain gives mode none. Unreadable or mismatched maps are added to `errors` and
## no terrain is built. `world_origin` places the terrain's first sample; `folder` is the package.
static func add(manifest: Dictionary, folder: String, root: Node3D, world_origin: RefCounted, errors: Array[String]) -> Dictionary:
	var none := {"mode": MODE_NONE, "samples": 0, "holes": 0, "node": null}
	if manifest.get("terrain") == null:
		return none
	var terrain: Dictionary = manifest["terrain"]
	var maps := _read_maps(terrain, folder, errors)
	if maps.is_empty():
		return none
	var width := int(terrain["size"][0])
	var rows := int(terrain["size"][1])
	var cell: float = terrain["cell_size_m"]
	# Heights are world Y already, so only X and Z come from the terrain's origin.
	var origin: Vector3 = world_origin.to_local([terrain["origin"][0], world_origin.origin[1], terrain["origin"][1]])
	# Terrain3D when it is there (placed by its import), the collision stand-in when it is not.
	var node := EngineAdapter.make_terrain3d(maps["heights"], maps["control"], maps["colours"], width, rows, cell, origin)
	var holes := TerrainMaps.hole_count(maps["holes"])
	var mode := MODE_TERRAIN3D
	if node == null:
		# A heightmap shape cannot have gaps, so a terrain with holes gets a triangle mesh instead.
		if holes > 0:
			node = EngineAdapter.make_faces_body(TerrainMaps.solid_faces(maps["heights"], maps["holes"], width, rows, cell))
		else:
			node = EngineAdapter.make_heightmap_body(maps["heights"], width, rows, cell)
		node.position = origin
		mode = MODE_HEIGHTMAP
	root.add_child(node)
	return {"mode": mode, "samples": width * rows, "holes": holes, "node": node}


## Reads and checks the terrain's files. Returns `{"heights", "control", "colours"}`, or an
## empty dictionary after adding what is wrong to `errors`.
static func _read_maps(terrain: Dictionary, folder: String, errors: Array[String]) -> Dictionary:
	var width := int(terrain["size"][0])
	var rows := int(terrain["size"][1])
	var height_image := _load(terrain["height"], folder, width, rows, errors)
	var material_image := _load(terrain["material_map"], folder, width, rows, errors)
	var colour_image := _load(terrain["color_map"], folder, width, rows, errors) if terrain["color_map"] != null else null
	var hole_image := _load(terrain["hole_map"], folder, width, rows, errors) if terrain["hole_map"] != null else null
	if height_image == null or material_image == null:
		return {}
	if (terrain["color_map"] != null and colour_image == null) or (terrain["hole_map"] != null and hole_image == null):
		return {}
	var heights := EngineAdapter.image_floats(height_image)
	var problem := TerrainMaps.height_problem(heights, width, rows)
	var holes := EngineAdapter.image_bytes(hole_image) if hole_image != null else PackedByteArray()
	var control := TerrainMaps.control_bytes(EngineAdapter.image_rgba8(material_image), holes, width * rows, terrain["materials"].size())
	if problem == "" and control.is_empty():
		problem = "terrain material map names a slot the manifest does not list"
	if problem != "":
		errors.append(problem)
		return {}
	var colours := EngineAdapter.image_rgba8(colour_image) if colour_image != null else PackedByteArray()
	return {"heights": heights, "control": control, "colours": colours, "holes": holes}


## Loads the image `name` from the package and checks it is `width` x `rows`; null on any problem.
static func _load(name: String, folder: String, width: int, rows: int, errors: Array[String]) -> Image:
	var path := PackagePath.join(folder, name, errors)
	if path.is_empty():
		return null
	var image := EngineAdapter.load_image(path, errors)
	if image != null and (image.get_width() != width or image.get_height() != rows):
		errors.append("%s: is %dx%d, the manifest's terrain size is %dx%d" % [name, image.get_width(), image.get_height(), width, rows])
		return null
	return image

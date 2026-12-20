## Draws the manifest's grass in two distance tiers (near and mid blade patches)
## from the `vegetation.grass` maps, standing on the terrain's height map (STBG-FR-12, STBG-15).
## Multimeshes per tier and tile, switched by visibility range. Features layer.
extends RefCounted

const EngineAdapter := preload("res://addons/stbg_runtime/adapter/engine_adapter.gd")
const GrassAdapter := preload("res://addons/stbg_runtime/adapter/grass_adapter.gd")
const GrassTiers := preload("res://addons/stbg_runtime/loader/grass_tiers.gd")
const PackagePath := preload("res://addons/stbg_runtime/loader/package_path.gd")

## Name of the node holding the tiers.
const GRASS_NODE_NAME := "Grass"
## Blades in one patch mesh of each tier, and the patch's width in metres before the tier's
## scale: the near patch is fine and full, the mid one (drawn wider) needs fewer blades.
const BLADES_PER_MESH := {GrassTiers.TIER_NEAR: 40, GrassTiers.TIER_MID: 20}
const PATCH_SPREAD_M := 1.0


## Adds the grass under `root` and returns `{"tiers": {tier name: instance count}, "instances": int}`.
## A manifest with no grass gives no tiers. Grass needs the terrain grid it shares: a missing
## terrain or an unreadable or mismatched map is added to `errors` and no grass is built.
static func add(manifest: Dictionary, folder: String, root: Node3D, world_origin: RefCounted, errors: Array[String]) -> Dictionary:
	var none := {"tiers": {}, "instances": 0}
	var vegetation: Variant = manifest.get("vegetation")
	if vegetation == null or vegetation["grass"] == null:
		return none
	var terrain: Variant = manifest.get("terrain")
	if terrain == null:
		errors.append("vegetation.grass needs the terrain block its maps share a grid with")
		return none
	var maps := _read_maps(vegetation["grass"], terrain, folder, errors)
	if maps.is_empty():
		return none
	# Heights are world Y already, so only X and Z come from the terrain's origin.
	var origin: Vector3 = world_origin.to_local([terrain["origin"][0], world_origin.origin[1], terrain["origin"][1]])
	var node := Node3D.new()
	node.name = GRASS_NODE_NAME
	var tiers := _add_tiers(node, maps, terrain, origin)
	root.add_child(node)
	var total := 0
	for count: int in tiers.values():
		total += count
	return {"tiers": tiers, "instances": total}


## Builds one node per tier under `node`; returns tier name to instance count.
static func _add_tiers(node: Node3D, maps: Dictionary, terrain: Dictionary, origin: Vector3) -> Dictionary:
	var counts := {}
	var material := GrassAdapter.make_grass_material()
	var width := int(terrain["size"][0])
	var rows := int(terrain["size"][1])
	for tier in GrassTiers.TIERS:
		var name: String = tier[GrassTiers.KEY_NAME]
		var planned := GrassTiers.build(tier, maps["density"], maps["heights"], maps["colours"], maps["ground"], width, rows, terrain["cell_size_m"], origin)
		counts[name] = planned["count"]
		# A tier nothing grows in is reported as empty and draws nothing.
		if planned["count"] == 0:
			continue
		var mesh := GrassAdapter.make_grass_mesh(BLADES_PER_MESH[name], PATCH_SPREAD_M)
		# One node per tile: a node's visibility range is measured to its own bounds.
		for key: Vector2i in planned["tiles"]:
			var buffer: PackedFloat32Array = planned["tiles"][key]
			var tile_name := "%s_%d_%d" % [name, key.x, key.y]
			node.add_child(GrassAdapter.make_grass_node(tile_name, mesh, material, buffer.size() / GrassTiers.FLOATS_PER_INSTANCE, buffer, tier[GrassTiers.KEY_BEGIN_M], tier[GrassTiers.KEY_END_M]))
	return counts


## Reads the grass maps and the terrain height they stand on. Returns `{"density", "heights",
## "colours", "ground"}`, or an empty dictionary after adding what is wrong to `errors`.
static func _read_maps(grass: Dictionary, terrain: Dictionary, folder: String, errors: Array[String]) -> Dictionary:
	var width := int(terrain["size"][0])
	var rows := int(terrain["size"][1])
	# A manifest that names no grass maps has no grass: nothing to read, nothing wrong.
	for key: String in ["density_map", "height_map", "color_map"]:
		if not grass.has(key) or not terrain.has("height"):
			return {}
	var density := _load(grass["density_map"], folder, width, rows, errors)
	var heights := _load(grass["height_map"], folder, width, rows, errors)
	var colours := _load(grass["color_map"], folder, width, rows, errors)
	var ground := _load(terrain["height"], folder, width, rows, errors)
	if density == null or heights == null or colours == null or ground == null:
		return {}
	return {
		"density": EngineAdapter.image_bytes(density), "heights": EngineAdapter.image_bytes(heights),
		"colours": EngineAdapter.image_rgba8(colours), "ground": EngineAdapter.image_floats(ground),
	}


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

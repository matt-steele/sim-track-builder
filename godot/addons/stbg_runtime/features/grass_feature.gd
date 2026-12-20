## Draws the manifest's grass as a field of short, fine, dense turf that follows the camera, in
## two rings (near and mid) read from the `vegetation.grass` maps and standing on the terrain's
## height map (STBG-FR-12, STBG-15). Past the rings the grass-textured ground carries on.
## Features layer.
extends RefCounted

const EngineAdapter := preload("res://addons/stbg_runtime/adapter/engine_adapter.gd")
const GrassAdapter := preload("res://addons/stbg_runtime/adapter/grass_adapter.gd")
const GrassFieldNode := preload("res://addons/stbg_runtime/adapter/grass_field_node.gd")
const GrassField := preload("res://addons/stbg_runtime/loader/grass_field.gd")
const PackagePath := preload("res://addons/stbg_runtime/loader/package_path.gd")

## Name of the node holding the field.
const GRASS_NODE_NAME := "Grass"
## Seed of each ring's blade layout (any fixed numbers; distinct so the rings do not line up).
## The grass block's optional look: grass shader uniforms set on every ring.
const KEY_LOOK := "look"
const RING_SEEDS := {GrassField.RING_NEAR: 11, GrassField.RING_MID: 23, GrassField.RING_FAR: 37}


## Adds the grass under `root` and returns `{"tiers": {ring name: blades}, "instances": int}`,
## the blades the field holds round the camera. A manifest with no grass gives no rings. Grass needs the terrain grid it shares: a missing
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
	var node := GrassFieldNode.new()
	node.name = GRASS_NODE_NAME
	var tiers := _add_rings(node, maps, terrain, origin, vegetation["grass"].get(KEY_LOOK, {}))
	root.add_child(node)
	var total := 0
	for count: int in tiers.values():
		total += count
	return {"tiers": tiers, "instances": total}


## Builds each ring's chunks under `node` (a grass field node); returns ring name to the blades
## one square of the ring holds, with the grass block's `look` (shader uniforms) on every ring.
## A map with no grass at all gives no rings.
static func _add_rings(node: Node3D, maps: Dictionary, terrain: Dictionary, origin: Vector3, look: Dictionary) -> Dictionary:
	var counts := {}
	if not GrassField.has_grass(EngineAdapter.image_bytes(maps["density"])):
		return counts
	var width := int(terrain["size"][0])
	var rows := int(terrain["size"][1])
	var cells := Vector2(float(width), float(rows))
	var ground := EngineAdapter.image_floats(maps["ground"])
	var textures := GrassAdapter.make_field_maps(EngineAdapter.image_rgba8(maps["colour"]), EngineAdapter.image_bytes(maps["density"]), EngineAdapter.image_bytes(maps["height"]), ground, width, rows)
	var heights := GrassField.height_range(ground) + Vector2(origin.y, origin.y)
	for ring in GrassField.RINGS:
		var name: String = ring[GrassField.KEY_NAME]
		var side: float = ring[GrassField.KEY_CHUNK_M]
		var blade_width: float = ring[GrassField.KEY_WIDTH_M]
		var mesh := GrassAdapter.make_field_mesh(GrassField.layout(ring, RING_SEEDS[name]), blade_width)
		var material := GrassAdapter.make_field_material(textures, origin, terrain["cell_size_m"], cells, GrassField.MAX_HEIGHT_M, blade_width, Vector2(ring[GrassField.KEY_FADE_BEGIN_M], ring[GrassField.KEY_FADE_END_M]), Vector2(ring.get(GrassField.KEY_FADE_IN_BEGIN_M, 0.0), ring.get(GrassField.KEY_FADE_IN_END_M, 0.0)))
		GrassAdapter.set_look(material, look)
		# One node per chunk, all drawing the ring's one mesh: each is culled by its own bounds.
		var chunks: Array[Node3D] = []
		var grid: int = ring[GrassField.KEY_GRID]
		for i in range(grid * grid):
			var chunk := GrassAdapter.make_chunk("%s_%d" % [name, i], mesh, material, side, heights)
			node.add_child(chunk)
			chunks.append(chunk)
		node.add_ring(chunks, func(x: float, z: float) -> Array[Vector2]: return GrassField.chunk_corners(ring, x, z))
		counts[name] = GrassField.blades_per_chunk(ring) * grid * grid
	return counts


## Reads the grass maps and the terrain height they stand on, as images. Returns `{"density",
## "height", "colour", "ground"}`, or an empty dictionary after
## adding what is wrong to `errors`.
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
	return {"density": density, "height": heights, "colour": colours, "ground": ground}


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

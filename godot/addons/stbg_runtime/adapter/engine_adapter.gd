## The only place the runtime calls engine APIs that load files or create resources
## (STBG-FR-16): glTF import, image loading, materials and multimeshes. A Godot upgrade that
## changes one of those calls changes this file and nothing in `loader/` or `features/`.
## Adapter layer: depends on no other add-on layer.
extends RefCounted

const ClassDefaults := preload("res://addons/stbg_runtime/adapter/class_defaults.gd")
const SeamCopies := preload("res://addons/stbg_runtime/adapter/seam_copies.gd")
const TerrainMaterial := preload("res://addons/stbg_runtime/adapter/terrain_material.gd")

## Material map slots a manifest names, and the `StandardMaterial3D` slot each fills.
const SLOT_ALBEDO := "albedo"
const SLOT_NORMAL := "normal"
## Materials whose id holds this word are decals, and the order they draw in after the road.
## Material class whose base colour carries paint in its alpha.
const CLASS_ASPHALT := "asphalt"
const DECAL_ID_WORD := "decal"
const DECAL_RENDER_PRIORITY := 1
const SLOT_EMISSION := "emission"
const SLOT_DETAIL_ALBEDO := "detail_albedo"
const SLOT_DETAIL_NORMAL := "detail_normal"
## Material parameter names a manifest may carry.
const PARAM_ROUGHNESS := "roughness"
const PARAM_METALLIC := "metallic"
const PARAM_TINT := "tint"
const PARAM_DETAIL_SCALE := "detail_scale"
const PARAM_DETAIL_MAGIC := "detail_magic"
const PARAM_DETAIL_NORMAL_SCALE := "detail_normal_scale"
## Manifest param for the brightest colour a detail-shader surface may show.
const PARAM_ALBEDO_CEILING := "albedo_ceiling"
## The detail shader, and the roughness used when a material gives none.
## Metadata name a placed mesh's holder node carries its manifest `role` under.
const ROLE_META := "stbg_role"
## The role of the road's meshes.
const ROAD_ROLE := "road"
const DETAIL_SHADER_PATH := "res://addons/stbg_runtime/adapter/detail.gdshader"
const DETAIL_DEFAULT_ROUGHNESS := 0.9
## Number of numbers in a colour parameter without alpha.
const COLOUR_RGB := 3
## Alpha-cutoff used for foliage-like classes.
const ALPHA_CUTOFF := 0.5
## Material classes drawn with alpha scissor (leaves, grass blades).
## The material class drawn by the foliage shader, and its adapter.
const CLASS_FOLIAGE := "foliage"
## The param that marks a material as an alpha-cut card.
const PARAM_ALPHA_CUTOFF := "alpha_cutoff"
const FoliageAdapter := preload("res://addons/stbg_runtime/adapter/foliage_adapter.gd")
const CUTOUT_CLASSES: Array[String] = ["foliage", "grass_blade", "fence"]


## Imports the `.glb` at `path` into a scene. Returns a plain wrapper node holding the glTF's
## root (so a mesh at the root can still be re-parented), or null with the reason in `errors`
## when the engine could not read it. The caller frees the wrapper.
static func load_glb(path: String, errors: Array[String]) -> Node3D:
	# A missing file is reported by name here, without an engine error line.
	if not FileAccess.file_exists(path):
		errors.append("%s: file not found" % path)
		return null
	# GLTFDocument reads straight from disk, so no editor import step is needed.
	var state := GLTFState.new()
	var document := GLTFDocument.new()
	var status := document.append_from_file(path, state)
	if status != OK:
		errors.append("%s: glTF import failed (error %d)" % [path, status])
		return null
	var root := document.generate_scene(state)
	if root == null or not root is Node3D:
		errors.append("%s: glTF holds no 3D scene" % path)
		if root != null:
			root.free()
		return null
	var wrapper := Node3D.new()
	wrapper.add_child(root)
	return wrapper


## Loads a PNG or EXR into a texture, or returns null with the reason in `errors`.
static func load_texture(path: String, errors: Array[String]) -> Texture2D:
	if not FileAccess.file_exists(path):
		errors.append("%s: file not found" % path)
		return null
	var image := Image.load_from_file(path)
	if image == null or image.is_empty():
		errors.append("%s: image could not be loaded" % path)
		return null
	# Every sampler filters with mipmaps; without them distant texels alias into shimmering noise.
	if not image.has_mipmaps() and not image.is_compressed():
		image.generate_mipmaps()
	return ImageTexture.create_from_image(image)


## A material for a manifest material's intent: its `class`, texture `maps` (slot to
## loaded texture) and numeric `params`. The add-on owns the shading, never the package.
static func make_material(material_class: String, maps: Dictionary, params: Dictionary) -> Material:
	# Materials that carry a ground tile size use the terrain shader (strata, de-tiling, haze).
	if TerrainMaterial.handles(params):
		return TerrainMaterial.make(maps, params)
	# A material with a detail map and a detail tiling gets the detail shader.
	if maps.has(SLOT_DETAIL_ALBEDO) and params.has(PARAM_DETAIL_SCALE):
		return make_detail_material(maps, params, material_class == CLASS_ASPHALT)
	# Leaf cards with a colour map get the foliage shader (wind, tone variation, translucency): the
	# foliage class, and any alpha-cut material (shrubs and plants name an `alpha_cutoff`).
	if maps.has(SLOT_ALBEDO) and (material_class == CLASS_FOLIAGE or params.has(PARAM_ALPHA_CUTOFF)):
		return FoliageAdapter.make_foliage_material(maps[SLOT_ALBEDO], params)
	var material := StandardMaterial3D.new()
	# Texture slots.
	if maps.has(SLOT_ALBEDO):
		material.albedo_texture = maps[SLOT_ALBEDO]
	if maps.has(SLOT_NORMAL):
		material.normal_enabled = true
		material.normal_texture = maps[SLOT_NORMAL]
	if maps.has(SLOT_EMISSION):
		material.emission_enabled = true
		material.emission_texture = maps[SLOT_EMISSION]
	# A material with no texture and no tint takes its class's fallback look, not plain white.
	var has_colour := maps.has(SLOT_ALBEDO) or params.has(PARAM_TINT)
	if not has_colour and ClassDefaults.colour_for(material_class) != null:
		material.albedo_color = ClassDefaults.colour_for(material_class)
		material.roughness = ClassDefaults.roughness_for(material_class, material.roughness)
	# A textured material of a class with a texture gain (asphalt) is darkened to a believable value.
	if maps.has(SLOT_ALBEDO):
		var gain := ClassDefaults.texture_gain_for(material_class)
		material.albedo_color = Color(gain, gain, gain)
	# Numbers and the tint colour.
	material.roughness = float(params.get(PARAM_ROUGHNESS, material.roughness))
	material.metallic = float(params.get(PARAM_METALLIC, material.metallic))
	var tint: Array = params.get(PARAM_TINT, [])
	if tint.size() >= COLOUR_RGB:
		material.albedo_color = Color(tint[0], tint[1], tint[2], tint[3] if tint.size() > COLOUR_RGB else 1.0)
	# Leaves, blades and fences are cut out rather than blended.
	if material_class in CUTOUT_CLASSES:
		material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA_SCISSOR
		material.alpha_scissor_threshold = ALPHA_CUTOFF
	return material


## A decal (tyre marks, stains) laid flat on the road: blended by its alpha, never written to
## the depth buffer and drawn after the road, so it shows no quad edge. Not a leaf card.
static func make_decal_material(maps: Dictionary, params: Dictionary) -> StandardMaterial3D:
	var material := StandardMaterial3D.new()
	# Step 1: blend by alpha and leave the depth buffer to the road underneath.
	material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	material.depth_draw_mode = BaseMaterial3D.DEPTH_DRAW_DISABLED
	material.render_priority = DECAL_RENDER_PRIORITY
	# Clamp at the quad's edges: a repeating texture blends the far edge in and draws an outline.
	material.texture_repeat = false
	# Step 2: the textures and roughness.
	if maps.has(SLOT_ALBEDO):
		material.albedo_texture = maps[SLOT_ALBEDO]
	if maps.has(SLOT_NORMAL):
		material.normal_enabled = true
		material.normal_texture = maps[SLOT_NORMAL]
	material.roughness = float(params.get(PARAM_ROUGHNESS, DETAIL_DEFAULT_ROUGHNESS))
	return material


## A material of the detail shader: the base colour at the UV times the detail map at world
## X and Z (`detail_scale` repeats per metre), plus an optional detail normal map.
static func make_detail_material(maps: Dictionary, params: Dictionary, alpha_is_paint: bool = false) -> ShaderMaterial:
	var material := ShaderMaterial.new()
	material.shader = load(DETAIL_SHADER_PATH)
	if maps.has(SLOT_ALBEDO):
		material.set_shader_parameter("albedo_map", maps[SLOT_ALBEDO])
	material.set_shader_parameter("detail_map", maps[SLOT_DETAIL_ALBEDO])
	if maps.has(SLOT_DETAIL_NORMAL):
		material.set_shader_parameter("detail_normal_map", maps[SLOT_DETAIL_NORMAL])
		material.set_shader_parameter("use_detail_normal", 1.0)
	material.set_shader_parameter("detail_scale", float(params[PARAM_DETAIL_SCALE]))
	material.set_shader_parameter("detail_magic", float(params.get(PARAM_DETAIL_MAGIC, 1.0)))
	material.set_shader_parameter("detail_normal_scale", float(params.get(PARAM_DETAIL_NORMAL_SCALE, 1.0)))
	material.set_shader_parameter("roughness_value", float(params.get(PARAM_ROUGHNESS, DETAIL_DEFAULT_ROUGHNESS)))
	# The road keeps its painted lines in the base colour's alpha.
	material.set_shader_parameter("alpha_is_paint", 1.0 if alpha_is_paint else 0.0)
	# A tint (RGB, linear) multiplies the base colour, so a preset can subdue a ground material.
	var tint: Array = params.get(PARAM_TINT, [])
	if tint.size() >= 3:
		material.set_shader_parameter("tint", Color(tint[0], tint[1], tint[2]))
	# A manifest may override the shader's default ceiling.
	if params.has(PARAM_ALBEDO_CEILING):
		material.set_shader_parameter("albedo_ceiling", float(params[PARAM_ALBEDO_CEILING]))
	return material


## A multimesh drawing `mesh` once per 12-float transform in `transforms` (Godot's own
## multimesh buffer order, so the buffer is handed over as it was read).
static func make_multimesh(mesh: Mesh, count: int, transforms: PackedFloat32Array) -> MultiMesh:
	var multimesh := MultiMesh.new()
	multimesh.transform_format = MultiMesh.TRANSFORM_3D
	multimesh.mesh = mesh
	multimesh.instance_count = count
	multimesh.buffer = transforms
	return multimesh


## The vertex positions of `mesh`'s surface `surface`; empty when the renderer keeps no geometry
## (the dummy renderer of a headless run).
static func surface_positions(mesh: ArrayMesh, surface: int) -> PackedVector3Array:
	var arrays := mesh.surface_get_arrays(surface)
	if arrays.is_empty():
		return PackedVector3Array()
	return arrays[Mesh.ARRAY_VERTEX]


## Every distinct material of the detail shader on the meshes under `root` whose holder has the
## road role (see `ROLE_META`): the materials that show rubber and wear.
static func road_materials(root: Node) -> Array[ShaderMaterial]:
	var found: Array[ShaderMaterial] = []
	var detail: Shader = load(DETAIL_SHADER_PATH)
	# Step 1: visit every holder of a road mesh.
	for holder: Node in root.find_children("*", "Node3D", true, false):
		if holder.get_meta(ROLE_META, "") != ROAD_ROLE:
			continue
		# Step 2: keep the detail-shader materials of its mesh instances, once each.
		for instance: MeshInstance3D in holder.find_children("*", "MeshInstance3D", true, false):
			var mesh := instance.mesh
			for surface in range(mesh.get_surface_count() if mesh != null else 0):
				var material: Material = mesh.surface_get_material(surface)
				if material is ShaderMaterial and material.shader == detail and not found.has(material):
					found.append(material)
	return found


## The triangle list of surface `surface` of `mesh` (empty for an unindexed surface, or when the
## renderer keeps no geometry).
static func surface_indices(mesh: ArrayMesh, surface: int) -> PackedInt32Array:
	var arrays := mesh.surface_get_arrays(surface)
	if arrays.is_empty() or arrays[Mesh.ARRAY_INDEX] == null:
		return PackedInt32Array()
	return arrays[Mesh.ARRAY_INDEX]


## Gives surface `surface` of `mesh` the second texture coordinates `uv2` (one per vertex),
## keeping every surface's geometry and material. Returns false, changing nothing, when the
## renderer keeps no geometry or `uv2` does not match the vertices. With a `seam` (from
## `track_space.gd` `split_seam`), the vertices it names are copied and its triangle list
## replaces the surface's, and `uv2` then has one entry per vertex including the copies.
static func set_surface_uv2(mesh: ArrayMesh, surface: int, uv2: PackedVector2Array, seam: Dictionary = {}) -> bool:
	var kept: Array[Array] = []
	var materials: Array[Material] = []
	# Step 1: read every surface, since a surface cannot be replaced alone.
	for i in range(mesh.get_surface_count()):
		var arrays := mesh.surface_get_arrays(i)
		if arrays.is_empty():
			return false
		kept.append(arrays)
		materials.append(mesh.surface_get_material(i))
	var copies: PackedInt32Array = seam.get("copies", PackedInt32Array())
	if uv2.size() != kept[surface][Mesh.ARRAY_VERTEX].size() + copies.size():
		return false
	if not copies.is_empty():
		kept[surface] = SeamCopies.append(kept[surface], copies, seam["indices"])
	kept[surface][Mesh.ARRAY_TEX_UV2] = uv2
	# Step 2: put them back in the same order with their materials.
	mesh.clear_surfaces()
	for i in range(kept.size()):
		mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, kept[i])
		mesh.surface_set_material(i, materials[i])
	return true


## A static collision body for `mesh`, tagged with the physics `surface_id` it stands on.
static func make_collision_body(mesh: Mesh, surface_id: String) -> StaticBody3D:
	var body := StaticBody3D.new()
	var shape := CollisionShape3D.new()
	shape.shape = mesh.create_trimesh_shape()
	body.add_child(shape)
	body.set_meta("surface", surface_id)
	return body


## Sky colours for the procedural sky (linear RGB), tuned to read as a clear day.
const SKY_TOP := Color(0.25, 0.45, 0.8)
const SKY_HORIZON := Color(0.65, 0.75, 0.85)
const GROUND_HORIZON := Color(0.55, 0.55, 0.5)
## Ambient light taken from the sky. Below 1 because sun plus full sky ambient blew pale ground
## out to white in the viewer (Cholla, STBG-23 feedback).
const AMBIENT_ENERGY := 0.4
## Name `RenderingServer` gives the Forward+ renderer.
const RENDERER_FORWARD_PLUS := "forward_plus"


## An `Environment` for the manifest's look: a procedural sky or the HDR panorama
## `hdri` (null for procedural), exponential fog of `fog_density` in `fog_colour` (0 for
## none), tone mapping scaled by `exposure_ev` stops, and SDFGI when `use_sdfgi`.
static func make_environment(hdri: Texture2D, fog_density: float, fog_colour: Color, exposure_ev: float, use_sdfgi: bool) -> Environment:
	var environment := Environment.new()
	# The sky: a panorama when one was given, otherwise computed from the sun light.
	var sky := Sky.new()
	if hdri != null:
		var panorama := PanoramaSkyMaterial.new()
		panorama.panorama = hdri
		sky.sky_material = panorama
	else:
		var procedural := ProceduralSkyMaterial.new()
		procedural.sky_top_color = SKY_TOP
		procedural.sky_horizon_color = SKY_HORIZON
		procedural.ground_horizon_color = GROUND_HORIZON
		procedural.ground_bottom_color = GROUND_HORIZON
		sky.sky_material = procedural
	environment.background_mode = Environment.BG_SKY
	environment.sky = sky
	# Light the scene from the sky.
	environment.ambient_light_source = Environment.AMBIENT_SOURCE_SKY
	environment.ambient_light_energy = AMBIENT_ENERGY
	# Filmic tone mapping; exposure compensation of N stops multiplies the scene by 2^N.
	environment.tonemap_mode = Environment.TONE_MAPPER_FILMIC
	environment.tonemap_exposure = pow(2.0, exposure_ev)
	# Fog, only when the package asks for some.
	environment.fog_enabled = fog_density > 0.0
	environment.fog_density = fog_density
	environment.fog_light_color = fog_colour
	# SDFGI exists only in the Forward+ renderer; elsewhere the scene is lit without it.
	environment.sdfgi_enabled = use_sdfgi and supports_sdfgi()
	return environment


## True when the running renderer can draw SDFGI (Forward+ only).
static func supports_sdfgi() -> bool:
	return RenderingServer.get_current_rendering_method() == RENDERER_FORWARD_PLUS


## A shadow-casting sun light named `Sun`.
static func make_sun() -> DirectionalLight3D:
	var sun := DirectionalLight3D.new()
	sun.name = "Sun"
	sun.shadow_enabled = true
	return sun


## A `VoxelGI` covering the box of half-size `half_extent` metres, for voxel GI mode.
static func make_voxel_gi(half_extent: Vector3) -> VoxelGI:
	var gi := VoxelGI.new()
	gi.name = "VoxelGI"
	gi.size = half_extent * 2.0
	return gi


## Terrain3D's class name, import slot order and node name.
const TERRAIN3D_CLASS := "Terrain3D"
const TERRAIN3D_SLOT_HEIGHT := 0
const TERRAIN3D_SLOT_CONTROL := 1
const TERRAIN3D_SLOT_COLOR := 2
## Name given to terrain nodes.
const TERRAIN_NODE_NAME := "Terrain"


## Loads the image at `path` (PNG or EXR) unchanged, or returns null with the reason in `errors`.
static func load_image(path: String, errors: Array[String]) -> Image:
	if not FileAccess.file_exists(path):
		errors.append("%s: file not found" % path)
		return null
	var image := Image.load_from_file(path)
	if image == null or image.is_empty():
		errors.append("%s: image could not be loaded" % path)
		return null
	return image


## The first channel of `image` as float32 samples, row by row.
static func image_floats(image: Image) -> PackedFloat32Array:
	var copy := image.duplicate() as Image
	copy.convert(Image.FORMAT_RF)
	return copy.get_data().to_float32_array()


## The image's pixels as RGBA8 bytes.
static func image_rgba8(image: Image) -> PackedByteArray:
	var copy := image.duplicate() as Image
	copy.convert(Image.FORMAT_RGBA8)
	return copy.get_data()


## The image's first channel as one byte per pixel.
static func image_bytes(image: Image) -> PackedByteArray:
	var copy := image.duplicate() as Image
	copy.convert(Image.FORMAT_R8)
	return copy.get_data()


## True when the Terrain3D extension is loaded in this engine.
static func has_terrain3d() -> bool:
	return ClassDB.class_exists(TERRAIN3D_CLASS)


## A `Terrain3D` node filled from the maps, or null when the extension is missing. `heights`
## are float32 samples, `control` the control words as bytes, `colours` RGBA8 bytes (empty
## for none), all `width` x `rows`; `cell_size_m` is the vertex spacing and `origin` the scene
## position of the first sample. Terrain3D keeps its data in world space and ignores its node's
## transform, so the origin goes to the import and the node stays at zero.
static func make_terrain3d(heights: PackedFloat32Array, control: PackedByteArray, colours: PackedByteArray, width: int, rows: int, cell_size_m: float, origin: Vector3) -> Node3D:
	if not has_terrain3d():
		return null
	var terrain := ClassDB.instantiate(TERRAIN3D_CLASS) as Node3D
	terrain.name = TERRAIN_NODE_NAME
	terrain.set("vertex_spacing", cell_size_m)
	# Terrain3D imports an array of images in height, control, colour order.
	var images: Array[Image] = [null, null, null]
	images[TERRAIN3D_SLOT_HEIGHT] = Image.create_from_data(width, rows, false, Image.FORMAT_RF, heights.to_byte_array())
	images[TERRAIN3D_SLOT_CONTROL] = Image.create_from_data(width, rows, false, Image.FORMAT_RF, control)
	if not colours.is_empty():
		images[TERRAIN3D_SLOT_COLOR] = Image.create_from_data(width, rows, false, Image.FORMAT_RGBA8, colours)
	terrain.get("data").call("import_images", images, origin, 0.0, 1.0)
	return terrain


## A collision-only stand-in for the terrain: a heightmap body whose first sample is at the
## body's origin. Used when the Terrain3D extension is missing and the terrain has no holes.
static func make_heightmap_body(heights: PackedFloat32Array, width: int, rows: int, cell_size_m: float) -> StaticBody3D:
	var shape := HeightMapShape3D.new()
	shape.map_width = width
	shape.map_depth = rows
	shape.map_data = heights
	var owner_shape := CollisionShape3D.new()
	owner_shape.shape = shape
	# The shape is centred on its body and one unit per sample; scale it to the cell size and
	# shift it so sample (0, 0) lands on the body's origin.
	owner_shape.scale = Vector3(cell_size_m, 1.0, cell_size_m)
	owner_shape.position = Vector3((width - 1) * 0.5 * cell_size_m, 0.0, (rows - 1) * 0.5 * cell_size_m)
	var body := StaticBody3D.new()
	body.name = TERRAIN_NODE_NAME
	body.add_child(owner_shape)
	return body


## A collision-only terrain with holes: a triangle-mesh body of `faces` (three vertices per
## triangle), since a heightmap shape cannot have gaps.
static func make_faces_body(faces: PackedVector3Array) -> StaticBody3D:
	var shape := ConcavePolygonShape3D.new()
	shape.set_faces(faces)
	var owner_shape := CollisionShape3D.new()
	owner_shape.shape = shape
	var body := StaticBody3D.new()
	body.name = TERRAIN_NODE_NAME
	body.add_child(owner_shape)
	return body


## Terrain3D's mesh asset class and the property names its instancer settings use.
const TERRAIN3D_MESH_ASSET_CLASS := "Terrain3DMeshAsset"
const PROP_LAST_LOD := "last_lod"
const PROP_LAST_SHADOW_LOD := "last_shadow_lod"
## Property of a mesh asset holding the distance in metres where LOD `n` ends: `lod<n>_range`.
const PROP_LOD_RANGE_FORMAT := "lod%d_range"
## Suffix Terrain3D reads a level of detail from in a mesh asset scene's node names.
const LOD_NODE_FORMAT := "%s_LOD%d"


## Share of a visibility distance over which an instance level fades in or out.
const VISIBILITY_FADE_FRACTION := 0.15


## A multimesh node drawing `mesh` once per transform, visible from `begin` to `end` metres
## (`end` 0 means no limit) and casting shadows when `cast_shadows` is true.
static func make_multimesh_node(node_name: String, mesh: Mesh, count: int, transforms: PackedFloat32Array, begin: float, end: float, cast_shadows: bool) -> MultiMeshInstance3D:
	var node := MultiMeshInstance3D.new()
	node.name = node_name
	node.multimesh = make_multimesh(mesh, count, transforms)
	node.visibility_range_begin = begin
	node.visibility_range_end = end
	# Every switch fades (dithered) over a margin, so nothing pops in or out at a hard line.
	node.visibility_range_begin_margin = begin * VISIBILITY_FADE_FRACTION
	node.visibility_range_end_margin = end * VISIBILITY_FADE_FRACTION
	if begin > 0.0 or end > 0.0:
		node.visibility_range_fade_mode = GeometryInstance3D.VISIBILITY_RANGE_FADE_SELF
	node.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_ON if cast_shadows else GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	return node


## Methods the instancer path calls, by owner: the terrain's assets, the instancer, a mesh asset.
const ASSETS_METHODS: Array[String] = ["set_mesh_asset", "get_mesh_count"]
const INSTANCER_METHODS: Array[String] = ["add_transforms"]
const MESH_ASSET_METHODS: Array[String] = ["set_scene_file"]
## Properties a mesh asset must hold for its LOD and shadow settings.
const MESH_ASSET_PROPERTIES: Array[String] = [PROP_LAST_LOD, PROP_LAST_SHADOW_LOD]


## True when `object` is not null and has every method in `methods`.
static func has_methods(object: Object, methods: Array[String]) -> bool:
	if object == null:
		return false
	for method in methods:
		if not object.has_method(method):
			return false
	return true


## True when `object` has every property named in `names`.
static func has_properties(object: Object, names: Array[String]) -> bool:
	var present := {}
	for property: Dictionary in object.get_property_list():
		present[property["name"]] = true
	for property_name in names:
		if not present.has(property_name):
			return false
	return true


## True when `assets`, `instancer` and a fresh mesh `asset` offer everything the instancer path
## calls, so a Terrain3D with other names is declined rather than half used.
static func terrain3d_instancing_ok(assets: Object, instancer: Object, asset: Object) -> bool:
	return has_methods(assets, ASSETS_METHODS) and has_methods(instancer, INSTANCER_METHODS) and has_methods(asset, MESH_ASSET_METHODS) and has_properties(asset, MESH_ASSET_PROPERTIES)


## Registers an instance set with a Terrain3D `terrain`: a new mesh asset after the ones it holds,
## made from `meshes` (best level first, at most four) whose LODs end at `ends_m`, then `transforms`
## (world positions) planted through its instancer. Returns false, changing nothing, when the
## extension's classes or any method or property used are missing, so the caller can draw the
## set another way.
static func add_instances_to_terrain3d(terrain: Node3D, species: String, meshes: Array[Mesh], ends_m: Array[float], transforms: Array[Transform3D]) -> bool:
	if terrain == null or not ClassDB.class_exists(TERRAIN3D_MESH_ASSET_CLASS):
		return false
	var assets: Object = terrain.get("assets")
	var instancer: Object = terrain.get("instancer")
	var asset := ClassDB.instantiate(TERRAIN3D_MESH_ASSET_CLASS) as Object
	if not terrain3d_instancing_ok(assets, instancer, asset):
		return false
	# One scene holds a mesh node per level, named so Terrain3D reads its level from the name.
	var scene := Node3D.new()
	scene.name = species
	for level in meshes.size():
		var holder := MeshInstance3D.new()
		holder.name = LOD_NODE_FORMAT % [species, level]
		holder.mesh = meshes[level]
		scene.add_child(holder)
		holder.owner = scene
	var packed := PackedScene.new()
	packed.pack(scene)
	scene.free()
	asset.call("set_scene_file", packed)
	# Every level draws and casts shadows, so a far tree still shadows the ground.
	asset.set(PROP_LAST_LOD, meshes.size() - 1)
	asset.set(PROP_LAST_SHADOW_LOD, meshes.size() - 1)
	for level in ends_m.size():
		asset.set(PROP_LOD_RANGE_FORMAT % level, ends_m[level])
	# The next free id, so assets the terrain already holds are kept.
	var asset_id := int(assets.call("get_mesh_count"))
	assets.call("set_mesh_asset", asset_id, asset)
	instancer.call("add_transforms", asset_id, transforms)
	return true

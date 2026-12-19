## The only place the runtime calls engine APIs that load files or create resources
## (STBG-FR-16): glTF import, image loading, materials and multimeshes. A Godot upgrade that
## changes one of those calls changes this file and nothing in `loader/` or `features/`.
## Adapter layer: depends on no other add-on layer.
extends RefCounted

## Material map slots a manifest names, and the `StandardMaterial3D` slot each fills.
const SLOT_ALBEDO := "albedo"
const SLOT_NORMAL := "normal"
const SLOT_EMISSION := "emission"
## Material parameter names a manifest may carry.
const PARAM_ROUGHNESS := "roughness"
const PARAM_METALLIC := "metallic"
const PARAM_TINT := "tint"
## Number of numbers in a colour parameter without alpha.
const COLOUR_RGB := 3
## Alpha-cutoff used for foliage-like classes.
const ALPHA_CUTOFF := 0.5
## Material classes drawn with alpha scissor (leaves, grass blades).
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
	return ImageTexture.create_from_image(image)


## A material for a manifest material's intent: its `class`, texture `maps` (slot to
## loaded texture) and numeric `params`. The add-on owns the shading, never the package.
static func make_material(material_class: String, maps: Dictionary, params: Dictionary) -> Material:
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


## A multimesh drawing `mesh` once per 12-float transform in `transforms` (Godot's own
## multimesh buffer order, so the buffer is handed over as it was read).
static func make_multimesh(mesh: Mesh, count: int, transforms: PackedFloat32Array) -> MultiMesh:
	var multimesh := MultiMesh.new()
	multimesh.transform_format = MultiMesh.TRANSFORM_3D
	multimesh.mesh = mesh
	multimesh.instance_count = count
	multimesh.buffer = transforms
	return multimesh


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
## Ambient light taken from the sky, at full strength.
const AMBIENT_ENERGY := 1.0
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

## Materials for the 3D preview drawn with our own track shaders (T-057): each
## preview part (`road`, `land`, or a drivable area kind) gets a ShaderMaterial
## built from TrackShaders' description, which is the same `.kn5` material the
## export writes. Materials and textures are made once per part and texture name
## and shared, so redrawing the preview never builds them again.
extends RefCounted

## Used for a part TrackShaders does not know, so a typo shows as plain grey.
const FALLBACK_COLOUR := Color(0.5, 0.5, 0.5)
## The `.kn5` name of the road's macro image, which carries the track's wear (T-175).
const ROAD_MACRO := "road_macro.dds"
## The `.kn5` name of the kerb texture, whose colour patterns follow the track's kerbs.
const KERB_TEXTURE := "kerb.dds"
## The `.kn5` name of the land's macro image, which carries the site photo (T-218).
const LAND_MACRO := "land_macro.dds"
## The `.kn5` name of the land's mask, which the site photo's colours fill (T-241).
const LAND_MASK := "land_mask.dds"

## Texture side, pixels (TrackShaders' preview size unless a test asks for less).
var texture_side: int = TrackShaders.PREVIEW_TEXTURE_SIDE
## Part name to Material, and `.kn5` texture name to Texture2D.
var _materials := {}
var _textures := {}
## The id of the ground material the land's textures show (T-216); empty is the lawn.
var ground := ""
## The land's photo macro as RoadWear.land_rgba gives it; empty when there is none (T-218).
var _land_macro := {}


## The material for preview part `part`, made on first use.
func for_part(part: String) -> Material:
	if not _materials.has(part):
		_materials[part] = build(TrackShaders.part_shading(part))
	return _materials[part]


## A ShaderMaterial for a TrackShaders description, or a grey StandardMaterial3D
## when the description is empty or its shader is missing.
func build(description: Dictionary) -> Material:
	var shader: Shader = null
	if description.has("shader") and ResourceLoader.exists(description["shader"]):
		shader = load(description["shader"])
	if shader == null:
		var plain := StandardMaterial3D.new()
		plain.albedo_color = FALLBACK_COLOUR
		return plain
	var material := ShaderMaterial.new()
	material.shader = shader
	var floats: Dictionary = description["floats"]
	for uniform in floats:
		material.set_shader_parameter(uniform, floats[uniform])
	var emissive: Color = description["emissive"]
	material.set_shader_parameter(description["emissive_uniform"], Vector3(emissive.r, emissive.g, emissive.b))
	var textures: Dictionary = description["textures"]
	for uniform in textures:
		var texture := texture_named(textures[uniform])
		if texture != null:
			material.set_shader_parameter(uniform, texture)
	_bind_land_macro(material, textures)
	return material


## The texture for `.kn5` texture name `name`, with mip maps, made on first use;
## null for a name the export never writes.
func texture_named(name: String) -> Texture2D:
	if not _textures.has(name):
		_textures[name] = image_texture(TrackShaders.texture_rgba_on(name, texture_side, ground))
	return _textures[name]


## Shows ground look `id` (a material id, then `#rrggbb` for a picked colour) on the land and grass areas (T-216): the textures that
## follow it are made again and put on every material already built. Returns true when
## the ground changed.
func set_ground(id: String) -> bool:
	if id == ground:
		return false
	ground = id
	for name in TrackShaders.ground_texture_names():
		_textures.erase(name)
	for part in _materials:
		var material: Material = _materials[part]
		if not material is ShaderMaterial:
			continue
		var textures: Dictionary = TrackShaders.part_shading(part).get("textures", {})
		for uniform in textures:
			if textures[uniform] in TrackShaders.ground_texture_names():
				material.set_shader_parameter(uniform, texture_named(textures[uniform]))
	return true


## An ImageTexture with mip maps from TrackShaders.texture_rgba's dictionary, or null when it is empty.
static func image_texture(data: Dictionary) -> ImageTexture:
	if not data.has("rgba"):
		return null
	var image := Image.create_from_data(data["width"], data["height"], false, Image.FORMAT_RGBA8, data["rgba"])
	image.generate_mipmaps()
	return ImageTexture.create_from_image(image)


## Draws the road (and pit lane) with the track's own macro image (T-175), from
## RoadWear.image_rgba's dictionary; an empty one puts the plain macro back.
func set_road_macro(data: Dictionary) -> void:
	var road: Material = for_part(TrackShaders.road_part())
	if not road is ShaderMaterial:
		return
	var texture: Texture2D = image_texture(data) if data.has("rgba") else texture_named(ROAD_MACRO)
	var textures: Dictionary = TrackShaders.part_shading(TrackShaders.road_part())["textures"]
	for uniform in textures:
		if textures[uniform] == ROAD_MACRO:
			road.set_shader_parameter(uniform, texture)


## Draws the land and grass areas with the site photo (T-218), from RoadWear.land_rgba's
## dictionary; an empty one puts the plain macro back. The photo is laid by world position
## over the square the dictionary names, as the export does.
func set_land_macro(data: Dictionary) -> void:
	_land_macro = data
	for part in _materials:
		var material: Material = _materials[part]
		if material is ShaderMaterial:
			_bind_land_macro(material, TrackShaders.part_shading(part).get("textures", {}))


## Puts the land's photo on `material` if it samples the land macro, or the plain ground
## back; `textures` is the material's uniform to texture name table. With a photo the mask
## comes from the photo's colours and each detail layer is a ground class's own texture
## (T-241); without one every layer is the grass detail, as the export writes it.
func _bind_land_macro(material: ShaderMaterial, textures: Dictionary) -> void:
	if not textures.values().has(LAND_MACRO):
		return
	var photo := _land_macro.has("rgba")
	var layered: Dictionary = TrackShaders.photo_land_textures() if photo else textures
	for uniform in textures:
		var name: String = textures[uniform]
		if name == LAND_MACRO:
			material.set_shader_parameter(uniform, image_texture(_land_macro) if photo else texture_named(LAND_MACRO))
		elif name == LAND_MASK and photo and _land_macro.has("mask"):
			material.set_shader_parameter(uniform, image_texture(_land_macro["mask"]))
		elif layered.has(uniform):
			material.set_shader_parameter(uniform, texture_named(layered[uniform]))
	material.set_shader_parameter("plan_macro_origin", Vector2(_land_macro.get("min_x", 0.0), _land_macro.get("min_z", 0.0)))
	material.set_shader_parameter("plan_macro_size", _land_macro.get("size_m", 0.0))


## Draws the kerbs with the track's own kerb texture (T-234), the colour patterns its kerbs
## use, from TerrainPreview.kerb_texture's dictionary; empty puts the plain one back.
func set_kerb_texture(data: Dictionary) -> void:
	var kerb: Material = for_part(TrackShaders.kerb_part())
	if not kerb is ShaderMaterial:
		return
	var textures: Dictionary = TrackShaders.part_shading(TrackShaders.kerb_part())["textures"]
	for uniform in textures:
		if textures[uniform] == KERB_TEXTURE:
			kerb.set_shader_parameter(uniform, image_texture(data) if data.has("rgba") else texture_named(KERB_TEXTURE))

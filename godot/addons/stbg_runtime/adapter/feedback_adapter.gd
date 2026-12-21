## Engine calls that turn sim feedback into what the renderer draws (STBG-26): R8 textures
## for the road's rubber and wear, and the wind's sway on the grass and foliage materials.
## Adapter layer: depends on no other add-on layer.
extends RefCounted

## Road shader uniforms the layers are bound to, by channel (see `detail.gdshader`).
const ROAD_MAP_UNIFORM := {"rubber": "rubber_map", "wear": "wear_map"}
## The strength uniform that switches each layer on.
const ROAD_STRENGTH_UNIFORM := {"rubber": "rubber_strength", "wear": "wear_strength"}
## Grass tip sway (`grass.gdshader`) in metres per metre per second of wind.
const GRASS_SWAY_PER_MS := 0.02
## Foliage bend (`foliage_card.gdshader`) in metres per metre per second of wind.
const FOLIAGE_BEND_PER_MS := 0.06
## Grass sway never exceeds this, metres.
const GRASS_SWAY_MAX_M := 0.25
## Foliage bend never exceeds this, metres.
const FOLIAGE_BEND_MAX_M := 0.6


## An R8 image from a layer's texels (`{columns, rows, r8}`); null when `texels` is empty.
static func make_layer_image(texels: Dictionary) -> Image:
	if texels.is_empty():
		return null
	return Image.create_from_data(texels["columns"], texels["rows"], false, Image.FORMAT_R8, texels["r8"])


## A texture showing `image`.
static func make_layer_texture(image: Image) -> ImageTexture:
	return ImageTexture.create_from_image(image)


## Replaces `texture`'s pixels with `image` in place (the renderer keeps the same resource, so
## every material using it changes). Returns false when the size differs.
static func update_layer_texture(texture: ImageTexture, image: Image) -> bool:
	if Vector2(image.get_size()) != texture.get_size():
		return false
	texture.update(image)
	return true


## Points `material`'s rubber or wear map at `texture` and switches the layer on at `strength`.
static func bind_road_layer(material: ShaderMaterial, channel: String, texture: Texture2D, strength: float) -> void:
	material.set_shader_parameter(ROAD_MAP_UNIFORM[channel], texture)
	material.set_shader_parameter(ROAD_STRENGTH_UNIFORM[channel], strength)


## Sets the grass and foliage sway from a world wind vector. Only its speed over the ground
## matters to the blades; either material may be null. Returns the speed used, metres per second.
static func set_wind_sway(grass: ShaderMaterial, foliage: ShaderMaterial, wind: Vector3) -> float:
	var speed := Vector2(wind.x, wind.z).length()
	if grass != null:
		grass.set_shader_parameter("wind_m", minf(speed * GRASS_SWAY_PER_MS, GRASS_SWAY_MAX_M))
	if foliage != null:
		foliage.set_shader_parameter("wind_strength_m", minf(speed * FOLIAGE_BEND_PER_MS, FOLIAGE_BEND_MAX_M))
	return speed

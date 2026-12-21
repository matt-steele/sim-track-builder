## Sim feedback in the scene (STBG-26): each refresh reads the rubber and wear layers and the
## wind from a feedback source and pushes them into the road, grass and foliage materials.
## The source is any object with `layer_texels(id)`, `wind(position, height)`, `rubber_id()`
## and `wear_id()`: the extension's `StbgFeedback` in Formula Libre, a fake in tests, so this
## add-on never needs the extension. Features layer: uses `adapter/`.
extends RefCounted

const Adapter := preload("res://addons/stbg_runtime/adapter/feedback_adapter.gd")

## How strongly the road shows rubber and wear once bound (the shader's `*_strength`).
const ROAD_LAYER_STRENGTH := 1.0
## Height above the ground at which the wind is read for the blades, metres.
const WIND_HEIGHT_M := 2.0

var _source: Object
var _roads: Array[ShaderMaterial] = []
var _grass: ShaderMaterial
var _foliage: ShaderMaterial
var _textures := {}
var _images := {}
var _wind_at := Vector3.ZERO


## A feature reading from `source`.
func _init(source: Object) -> void:
	_source = source


## Shows rubber and wear on `road` (a material using `detail.gdshader`).
func bind_road(road: ShaderMaterial) -> void:
	bind_roads([road])


## Shows rubber and wear on every material of `roads` (each using `detail.gdshader`), as a loaded
## track's road meshes may use several (STBG-29).
func bind_roads(roads: Array[ShaderMaterial]) -> void:
	_roads = roads.duplicate()
	_textures.clear()
	_images.clear()
	refresh_road()


## Sways `grass` and `foliage` (either may be null) with the wind read at `position`.
func bind_wind(grass: ShaderMaterial, foliage: ShaderMaterial, position: Vector3) -> void:
	_grass = grass
	_foliage = foliage
	_wind_at = position
	refresh_wind()


## Re-reads the layers and the wind. Call it as often as the picture should change.
func refresh() -> void:
	refresh_road()
	refresh_wind()


## Uploads the current rubber and wear layers; the first call makes each texture, later calls
## update it in place.
func refresh_road() -> void:
	if _roads.is_empty():
		return
	for channel: String in Adapter.ROAD_MAP_UNIFORM:
		var image := Adapter.make_layer_image(_source.layer_texels(_source.call(channel + "_id")))
		if image == null:
			continue
		_images[channel] = image
		if _textures.has(channel):
			Adapter.update_layer_texture(_textures[channel], image)
			continue
		_textures[channel] = Adapter.make_layer_texture(image)
		for road in _roads:
			Adapter.bind_road_layer(road, channel, _textures[channel], ROAD_LAYER_STRENGTH)


## Sets the blades' sway from the wind now.
func refresh_wind() -> void:
	if _grass == null and _foliage == null:
		return
	Adapter.set_wind_sway(_grass, _foliage, _source.wind(_wind_at, WIND_HEIGHT_M))


## The texture currently shown for `channel` ("rubber" or "wear"), or null before the road is bound.
func texture_for(channel: String) -> ImageTexture:
	return _textures.get(channel)


## The pixels last sent to the renderer for `channel`, for tests and tools to read back: a
## texture in a headless run cannot be read after an update.
func image_for(channel: String) -> Image:
	return _images.get(channel)

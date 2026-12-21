## Unit tests for addons/stbg_runtime/adapter/feedback_adapter.gd.
extends "res://tests/unit_test.gd"

const Adapter := preload("res://addons/stbg_runtime/adapter/feedback_adapter.gd")


## Texels of a 2 x 2 layer with one marked cell.
func _texels(mark: int) -> Dictionary:
	return {"columns": 2, "rows": 2, "r8": PackedByteArray([0, mark, 0, 0])}


func test_make_layer_image_is_r8_with_the_bytes() -> void:
	var image := Adapter.make_layer_image(_texels(200))
	check(image.get_format() == Image.FORMAT_R8 and image.get_size() == Vector2i(2, 2), "R8 2x2")
	check(image.get_data()[1] == 200, "byte kept")
	check(Adapter.make_layer_image({}) == null, "empty texels give no image")


func test_update_layer_texture_keeps_the_resource_and_refuses_a_new_size() -> void:
	var texture := Adapter.make_layer_texture(Adapter.make_layer_image(_texels(10)))
	check(texture.get_size() == Vector2(2, 2), "texture size")
	check(Adapter.update_layer_texture(texture, Adapter.make_layer_image(_texels(250))), "updated")
	var bigger := {"columns": 3, "rows": 2, "r8": PackedByteArray([0, 0, 0, 0, 0, 0])}
	check(not Adapter.update_layer_texture(texture, Adapter.make_layer_image(bigger)), "size change refused")


func test_bind_road_layer_sets_map_and_strength() -> void:
	var material := ShaderMaterial.new()
	var texture := Adapter.make_layer_texture(Adapter.make_layer_image(_texels(1)))
	Adapter.bind_road_layer(material, "rubber", texture, 0.8)
	check(material.get_shader_parameter("rubber_map") == texture, "map")
	check_near(material.get_shader_parameter("rubber_strength"), 0.8, "strength")
	Adapter.bind_road_layer(material, "wear", texture, 0.5)
	check_near(material.get_shader_parameter("wear_strength"), 0.5, "wear strength")


func test_set_wind_sway_scales_with_ground_speed_and_caps() -> void:
	var grass := ShaderMaterial.new()
	var foliage := ShaderMaterial.new()
	var speed := Adapter.set_wind_sway(grass, foliage, Vector3(3.0, 9.0, 4.0))
	check_near(speed, 5.0, "ground speed ignores the vertical")
	check_near(grass.get_shader_parameter("wind_m"), 5.0 * Adapter.GRASS_SWAY_PER_MS, "grass sway")
	check_near(foliage.get_shader_parameter("wind_strength_m"), 5.0 * Adapter.FOLIAGE_BEND_PER_MS, "foliage bend")
	Adapter.set_wind_sway(grass, null, Vector3(1000.0, 0.0, 0.0))
	check_near(grass.get_shader_parameter("wind_m"), Adapter.GRASS_SWAY_MAX_M, "capped")
	check_near(Adapter.set_wind_sway(null, null, Vector3.ZERO), 0.0, "null materials are fine")

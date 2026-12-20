## Unit tests for the terrain shader material: class routing, texture and parameter pass-through.
extends "res://tests/unit_test.gd"

const TerrainMaterial := preload("res://addons/stbg_runtime/adapter/terrain_material.gd")


func test_handles_materials_that_carry_a_tile_size() -> void:
	check(TerrainMaterial.handles({"tile_m": 8.0}), "tile size selects the shader")
	check(not TerrainMaterial.handles({"roughness": 0.9}), "plain material is not ground")


func test_make_passes_texture_and_known_params() -> void:
	var texture := ImageTexture.create_from_image(Image.create(2, 2, false, Image.FORMAT_RGB8))
	var material := TerrainMaterial.make({"albedo": texture}, {"tile_m": 9.0, "rock_colour_a": [0.1, 0.2, 0.3], "roughness": 0.5, "unknown": 7})
	check(material.get_shader_parameter("albedo_tex") == texture, "albedo")
	check_near(material.get_shader_parameter("tile_m"), 9.0, "tile")
	check(material.get_shader_parameter("rock_colour_a").is_equal_approx(Color(0.1, 0.2, 0.3, 1.0)), "colour")
	check_near(material.get_shader_parameter("roughness_value"), 0.5, "roughness maps to its uniform")
	check(material.get_shader_parameter("unknown") == null, "unknown ignored")


func test_set_waterline_sets_the_level_uniform() -> void:
	var material := TerrainMaterial.make({}, {})
	TerrainMaterial.set_waterline(material, 3.5)
	check_near(material.get_shader_parameter("water_level_m"), 3.5, "level")


func test_shader_value_turns_colour_arrays_into_colours() -> void:
	check(TerrainMaterial.shader_value([0.1, 0.2, 0.3]).is_equal_approx(Color(0.1, 0.2, 0.3, 1.0)), "rgb colour")
	check(is_equal_approx(TerrainMaterial.shader_value(0.5), 0.5), "number stays")

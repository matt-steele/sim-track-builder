## Unit tests for addons/stbg_runtime/features/water_feature.gd.
extends "res://tests/unit_test.gd"

const Feature := preload("res://addons/stbg_runtime/features/water_feature.gd")


func test_no_water_block_adds_nothing() -> void:
	var root := Node3D.new()
	check(Feature.add({"lighting": {}}, root) == null and root.get_child_count() == 0, "nothing added")
	root.free()


func test_water_block_adds_a_surface_at_the_level_with_the_given_parameters() -> void:
	var root := Node3D.new()
	var manifest := {"lighting": {"water": {"level_m": 2.5, "centre": [10.0, -20.0], "wave_height_m": 0.9}}}
	var node: MeshInstance3D = Feature.add(manifest, root)
	check(node != null and node.name == "Water" and root.has_node("Water"), "node added")
	check(node.position.is_equal_approx(Vector3(10.0, 2.5, -20.0)), "centred at the level")
	var material: ShaderMaterial = node.material_override
	check(is_equal_approx(material.get_shader_parameter("wave_height_m"), 0.9), "parameter set")
	root.free()


func test_the_surface_centres_on_the_chunks_when_no_centre_is_given() -> void:
	var root := Node3D.new()
	var manifest := {"lighting": {"water": {"level_m": 0.0}}, "chunks": [{"bounds_min": [0, 0, 0], "bounds_max": [100, 5, 40]}, {"bounds_min": [100, 0, 0], "bounds_max": [300, 5, 40]}]}
	var node: MeshInstance3D = Feature.add(manifest, root)
	check(is_equal_approx(node.position.x, 150.0) and is_equal_approx(node.position.z, 20.0), "chunk centre")
	var bare: MeshInstance3D = Feature.add({"lighting": {"water": {"level_m": 0.0}}}, root)
	check(is_equal_approx(bare.position.x, 0.0), "origin without chunks")
	root.free()


func test_apply_waterline_sets_only_ground_shader_materials() -> void:
	var ground := ShaderMaterial.new()
	ground.shader = load(Feature.TerrainMaterial.SHADER_PATH)
	var other := ShaderMaterial.new()
	other.shader = load("res://addons/stbg_runtime/adapter/water.gdshader")
	Feature.apply_waterline({"g": ground, "o": other, "s": StandardMaterial3D.new()}, -4.0)
	check(is_equal_approx(ground.get_shader_parameter("water_level_m"), -4.0), "ground gets the level")
	check(other.get_shader_parameter("water_level_m") == null, "other shader untouched")


func test_shore_keys_reach_the_ground_material() -> void:
	var ground := ShaderMaterial.new()
	ground.shader = load(Feature.TerrainMaterial.SHADER_PATH)
	Feature.apply_waterline({"g": ground}, 0.0, Feature._shore_params({"shore_band_m": 5, "shore_colour": [1, 0.9, 0.7]}))
	check(is_equal_approx(ground.get_shader_parameter("shore_band_m"), 5.0), "band width")
	check(ground.get_shader_parameter("shore_colour") is Color, "colour")

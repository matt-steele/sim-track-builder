## Unit tests for addons/stbg_runtime/features/foliage_look_feature.gd.
extends "res://tests/unit_test.gd"

const Feature := preload("res://addons/stbg_runtime/features/foliage_look_feature.gd")


func _leaf_material() -> ShaderMaterial:
	var material := ShaderMaterial.new()
	material.shader = load(Feature.SHADER_PATH)
	return material


func test_the_block_sets_uniforms_on_leaf_cards_only() -> void:
	var leaf := _leaf_material()
	var other := ShaderMaterial.new()
	var manifest := {"lighting": {"foliage": {"albedo_tint": [2.0, 2.5, 1.5], "translucency": 0.7}}}
	var changed: int = Feature.add(manifest, {"l": leaf, "o": other, "s": StandardMaterial3D.new()})
	check(changed == 1, "one material changed")
	check(leaf.get_shader_parameter("albedo_tint").is_equal_approx(Color(2.0, 2.5, 1.5)), "tint is a colour")
	check(is_equal_approx(leaf.get_shader_parameter("translucency"), 0.7), "number passes through")


func test_no_block_changes_the_material_not_at_all() -> void:
	var leaf := _leaf_material()
	check(Feature.add({}, {"l": leaf}) == 1, "counted")
	check(leaf.get_shader_parameter("albedo_tint") == null, "nothing set")


func test_shader_value_converts_colours_only() -> void:
	check(Feature.shader_value([0.1, 0.2, 0.3]).is_equal_approx(Color(0.1, 0.2, 0.3, 1.0)), "rgb")
	check(Feature.shader_value([0.1, 0.2, 0.3, 0.5]).is_equal_approx(Color(0.1, 0.2, 0.3, 0.5)), "rgba")
	check(Feature.shader_value(0.4) == 0.4, "number")

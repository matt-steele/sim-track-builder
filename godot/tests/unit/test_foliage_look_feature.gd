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


func test_a_material_override_wins_over_the_block_for_that_material_only() -> void:
	var trees := _leaf_material()
	var grass := _leaf_material()
	var block := {"leaf_gain": 1.5, "materials": {"grass": {"leaf_gain": 1.9, "leaf_greening": 0.3}}}
	check(Feature.add({"lighting": {"foliage": block}}, {"trees": trees, "grass": grass}) == 2, "two changed")
	check(is_equal_approx(trees.get_shader_parameter("leaf_gain"), 1.5), "trees keep the block value")
	check(trees.get_shader_parameter("leaf_greening") == null, "trees take no grass override")
	check(is_equal_approx(grass.get_shader_parameter("leaf_gain"), 1.9), "grass override wins")
	check(is_equal_approx(grass.get_shader_parameter("leaf_greening"), 0.3), "grass greening")


func test_no_block_changes_the_material_not_at_all() -> void:
	var leaf := _leaf_material()
	check(Feature.add({}, {"l": leaf}) == 1, "counted")
	check(leaf.get_shader_parameter("albedo_tint") == null, "nothing set")


func test_shader_value_converts_colours_only() -> void:
	check(Feature.shader_value([0.1, 0.2, 0.3]).is_equal_approx(Color(0.1, 0.2, 0.3, 1.0)), "rgb")
	check(Feature.shader_value([0.1, 0.2, 0.3, 0.5]).is_equal_approx(Color(0.1, 0.2, 0.3, 0.5)), "rgba")
	check(Feature.shader_value(0.4) == 0.4, "number")

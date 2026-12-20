## Unit tests for addons/stbg_runtime/features/ground_look_feature.gd.
extends "res://tests/unit_test.gd"

const Feature := preload("res://addons/stbg_runtime/features/ground_look_feature.gd")


func _ground_material() -> ShaderMaterial:
	var material := ShaderMaterial.new()
	material.shader = load(Feature.TerrainMaterial.SHADER_PATH)
	return material


func test_the_block_sets_uniforms_on_ground_materials_only() -> void:
	var ground := _ground_material()
	var other := ShaderMaterial.new()
	var manifest := {"lighting": {"ground": {"tint": [1.0, 0.8, 0.5], "macro_strength": 0.4}}}
	var changed: int = Feature.add(manifest, {"g": ground, "o": other, "s": StandardMaterial3D.new()})
	check(changed == 1, "one material changed")
	check(ground.get_shader_parameter("tint").is_equal_approx(Color(1.0, 0.8, 0.5)), "tint is a colour")
	check(is_equal_approx(ground.get_shader_parameter("macro_strength"), 0.4), "number passes through")


func test_no_block_changes_nothing() -> void:
	check(Feature.add({"lighting": {}}, {"g": _ground_material()}) == 0, "nothing changed")

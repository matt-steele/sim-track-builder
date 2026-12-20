## Unit tests for addons/stbg_runtime/adapter/foliage_adapter.gd.
extends "res://tests/unit_test.gd"

const Adapter := preload("res://addons/stbg_runtime/adapter/foliage_adapter.gd")


func test_make_foliage_material_uses_the_card_shader_and_the_colour_map() -> void:
	var texture := PlaceholderTexture2D.new()
	var material := Adapter.make_foliage_material(texture) as ShaderMaterial
	check(material.shader.resource_path == Adapter.FOLIAGE_SHADER_PATH, "card shader")
	check(material.get_shader_parameter(Adapter.ALBEDO_UNIFORM) == texture, "colour map")
	check(material.get_shader_parameter("wind_strength_m") == null, "no params keeps the shader default")


func test_make_foliage_material_applies_params_and_ignores_unknown_keys() -> void:
	var params := {"wind_strength_m": 0.3, "translucency": 0.6, "bogus": 9.0}
	var material := Adapter.make_foliage_material(PlaceholderTexture2D.new(), params) as ShaderMaterial
	check(is_equal_approx(material.get_shader_parameter("wind_strength_m"), 0.3), "wind set")
	check(is_equal_approx(material.get_shader_parameter("translucency"), 0.6), "translucency set")
	check(material.get_shader_parameter("bogus") == null, "unknown key ignored")


func test_make_foliage_material_takes_the_lighting_and_colour_keys() -> void:
	var material: ShaderMaterial = Adapter.make_foliage_material(null, {"normal_up_bias": 0.3, "leaf_gain": 1.4, "leaf_greening": 0.5})
	check(is_equal_approx(material.get_shader_parameter("normal_up_bias"), 0.3), "up bias")
	check(is_equal_approx(material.get_shader_parameter("leaf_gain"), 1.4), "gain")
	check(is_equal_approx(material.get_shader_parameter("leaf_greening"), 0.5), "greening")

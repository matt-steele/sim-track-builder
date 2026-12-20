## Unit tests for addons/stbg_runtime/adapter/class_defaults.gd and its use by make_material.
extends "res://tests/unit_test.gd"

const Defaults := preload("res://addons/stbg_runtime/adapter/class_defaults.gd")
const Adapter := preload("res://addons/stbg_runtime/adapter/engine_adapter.gd")


func test_colour_for_known_class_is_not_white() -> void:
	var colour: Variant = Defaults.colour_for("foliage")
	check(colour is Color and colour != Color.WHITE, "foliage has a colour")


func test_colour_for_unknown_class_is_null() -> void:
	check(Defaults.colour_for("generic") == null, "generic has none")


func test_roughness_for_uses_the_class_or_the_fallback() -> void:
	check(is_equal_approx(Defaults.roughness_for("asphalt", 0.1), 0.92), "class value")
	check(is_equal_approx(Defaults.roughness_for("generic", 0.1), 0.1), "fallback")


func test_make_material_uses_the_class_look_only_without_colour() -> void:
	var bare: StandardMaterial3D = Adapter.make_material("bark", {}, {})
	check(bare.albedo_color == Defaults.colour_for("bark"), "bare material takes the class colour")
	var tinted: StandardMaterial3D = Adapter.make_material("bark", {}, {"tint": [1, 1, 1]})
	check(tinted.albedo_color == Color(1, 1, 1), "a tint wins")


func test_texture_gain_darkens_asphalt_only() -> void:
	check(Defaults.texture_gain_for("asphalt") < 1.0, "asphalt gain")
	check(is_equal_approx(Defaults.texture_gain_for("grass"), 1.0), "other classes keep 1.0")

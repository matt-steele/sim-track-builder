## Unit tests for addons/stbg_runtime/adapter/sun_flare.gd.
extends "res://tests/unit_test.gd"

const Flare := preload("res://addons/stbg_runtime/adapter/sun_flare.gd")


func test_make_builds_a_hidden_full_screen_layer() -> void:
	var sun := DirectionalLight3D.new()
	var flare := Flare.make(sun)
	check(flare.name == Flare.NODE_NAME and flare.layer == Flare.LAYER, "named, layered")
	var rect := flare.get_child(0) as ColorRect
	check(rect != null and not rect.visible, "hidden until the sun is in view")
	var material := rect.material as ShaderMaterial
	check(material != null and material.shader.code.contains("shader_type canvas_item"), "flare shader")
	check(rect.mouse_filter == Control.MOUSE_FILTER_IGNORE, "never takes the mouse")
	flare.free()
	sun.free()


func test_strength_is_full_in_the_middle_and_fades_at_edges_and_horizon() -> void:
	check(is_equal_approx(Flare.strength(Vector2(0.5, 0.5), true, 0.3), 1.0), "middle, sun up")
	check(Flare.strength(Vector2(0.5, 0.5), false, 0.3) == 0.0, "behind the camera")
	check(Flare.strength(Vector2(0.5, 0.5), true, -0.1) == 0.0, "below the horizon")
	check(Flare.strength(Vector2(1.2, 0.5), true, 0.3) == 0.0, "off the screen")
	var edge := Flare.strength(Vector2(Flare.EDGE_FADE * 0.5, 0.5), true, 0.3)
	check(edge > 0.0 and edge < 1.0, "fading near the edge")
	var low := Flare.strength(Vector2(0.5, 0.5), true, Flare.HORIZON_FADE * 0.5)
	check(is_equal_approx(low, 0.5), "fading at the horizon")


func test_process_outside_a_tree_does_nothing() -> void:
	var sun := DirectionalLight3D.new()
	var flare := Flare.make(sun)
	flare._process(0.016)
	check(not (flare.get_child(0) as ColorRect).visible, "still hidden")
	flare.free()
	sun.free()

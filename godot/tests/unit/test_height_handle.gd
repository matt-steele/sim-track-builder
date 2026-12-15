## Unit tests for ui/preview3d/height_handle.gd.
extends "res://tests/unit_test.gd"

const HeightHandle := preload("res://ui/preview3d/height_handle.gd")


func test_init_builds_a_hidden_shaft_and_knob() -> void:
	var h: Node3D = add(HeightHandle.new())
	check(h.get_child_count() == 2 and not h.visible, "parts or visibility")


func test_place_moves_shows_and_sizes() -> void:
	var h: Node3D = add(HeightHandle.new())
	h.place(Vector3(1, 2, 3), 100.0)
	check(h.visible and h.position == Vector3(1, 2, 3), "not placed")
	check_near(h.scale.x, HeightHandle.camera_scale(100.0), "scale")


func test_camera_scale_grows_with_distance_and_never_goes_negative() -> void:
	check_near(HeightHandle.camera_scale(100.0), 100.0 * HeightHandle.SCREEN_FRACTION, "scale")
	check(HeightHandle.camera_scale(-5.0) == 0.0, "negative distance")


func test_knob_and_grab_radius_follow_the_scale() -> void:
	var h: Node3D = add(HeightHandle.new())
	h.place(Vector3(0, 10, 0), 50.0)
	var s := HeightHandle.camera_scale(50.0)
	check_near(h.knob_position().y, 10.0 + HeightHandle.SHAFT_LENGTH * s, "knob height")
	check_near(h.grab_radius(), HeightHandle.KNOB_RADIUS * s, "grab radius")


func test_set_hot_changes_the_colour() -> void:
	var h: Node3D = add(HeightHandle.new())
	h.set_hot(true)
	check(h._material.albedo_color == HeightHandle.COLOUR_HOT, "hot")
	h.set_hot(false)
	check(h._material.albedo_color == HeightHandle.COLOUR, "cold")

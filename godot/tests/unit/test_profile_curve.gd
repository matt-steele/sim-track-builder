## Unit tests for ui/profile_curve.gd.
extends "res://tests/unit_test.gd"

const ProfileCurve := preload("res://ui/profile_curve.gd")


## A 300 by 150 curve editor showing a crown.
func _curve() -> Control:
	var curve: Control = add(ProfileCurve.new())
	curve.size = Vector2(300, 150)
	var points := PackedVector2Array([Vector2(-1, -0.02), Vector2(0, 0), Vector2(1, -0.02)])
	curve.show_curve(points, points, 1)
	return curve


## A left button event.
func _left(pressed: bool, at: Vector2, double := false) -> InputEventMouseButton:
	var e := InputEventMouseButton.new()
	e.button_index = MOUSE_BUTTON_LEFT
	e.pressed = pressed
	e.position = at
	e.double_click = double
	return e


func test_pixels_and_values_round_trip() -> void:
	var curve := _curve()
	var at: Vector2 = curve.to_pixel(0.5, 0.06)
	var back: Vector2 = curve.from_pixel(at)
	check_near(back.x, 0.5, "u")
	check_near(back.y, 0.06, "h")
	check_near(curve.to_pixel(-1.0, 0.0).x, ProfileCurve.PADDING_PX, "left edge")
	check(curve.selected == 1 and curve.points.size() == 3, "shown")


func test_point_under_finds_the_nearest_point() -> void:
	var curve := _curve()
	check(curve.point_under(curve.to_pixel(0.0, 0.0)) == 1, "centre")
	check(curve.point_under(Vector2(150, 5)) == -1, "empty space")


func test_pressing_and_dragging_a_point() -> void:
	var curve := _curve()
	var picked: Array = []
	var moved: Array = []
	curve.point_selected.connect(func(i: int) -> void: picked.append(i))
	curve.point_moved.connect(func(i: int, u: float, h: float) -> void: moved.append([i, u, h]))
	var at: Vector2 = curve.to_pixel(0.0, 0.0)
	check(curve.handle_input(_left(true, at)), "press not used")
	var motion := InputEventMouseMotion.new()
	motion.position = curve.to_pixel(0.1, 0.05)
	check(curve.handle_input(motion), "drag not used")
	check(curve.handle_input(_left(false, motion.position)), "release not used")
	check(picked == [1] and moved.size() == 1 and moved[0][0] == 1, "signals")
	check_near(moved[0][2], 0.05, "dragged height")
	check(not curve.handle_input(motion), "drag after release")


func test_double_click_adds_and_other_events_pass() -> void:
	var curve := _curve()
	var added: Array = []
	curve.point_added.connect(func(u: float) -> void: added.append(u))
	check(curve.handle_input(_left(true, curve.to_pixel(0.5, 0.0), true)), "double click")
	check(added.size() == 1, "not added")
	check_near(added[0], 0.5, "where")
	check(not curve.handle_input(InputEventKey.new()), "key used")
	curve._gui_input(_left(true, curve.to_pixel(-0.5, 0.0), true))
	check(added.size() == 2, "gui input not handled")


func test_draws_without_errors() -> void:
	var curve := _curve()
	curve.queue_redraw()
	await tree.process_frame
	check(curve.custom_minimum_size.y == ProfileCurve.HEIGHT_PX, "height")

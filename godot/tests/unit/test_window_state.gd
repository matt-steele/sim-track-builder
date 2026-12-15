## Unit tests for ui/window_state.gd.
extends "res://tests/unit_test.gd"

const WindowState := preload("res://ui/window_state.gd")


func test_capture_reads_size_position_and_mode() -> void:
	var window := Window.new()
	window.size = Vector2i(900, 700)
	window.position = Vector2i(10, 20)
	var data := WindowState.capture(window)
	check(data[WindowState.KEY_SIZE] == Vector2i(900, 700), "size")
	check(data[WindowState.KEY_POSITION] == Vector2i(10, 20), "position")
	check(data[WindowState.KEY_MAXIMIZED] == false, "maximised flag")
	window.free()


func test_apply_sets_size_and_respects_the_minimum() -> void:
	var window := Window.new()
	window.min_size = Vector2i(500, 400)
	var ok := WindowState.apply(window, {WindowState.KEY_SIZE: Vector2i(100, 100), WindowState.KEY_POSITION: Vector2i(0, 0)})
	check(ok and window.size == Vector2i(500, 400), "minimum not respected: %s" % window.size)
	window.free()


func test_apply_rejects_bad_data() -> void:
	var window := Window.new()
	check(not WindowState.apply(window, null), "null accepted")
	check(not WindowState.apply(window, {WindowState.KEY_SIZE: "big"}), "bad size accepted")
	window.free()


func test_a_position_far_off_every_screen_is_not_on_screen() -> void:
	check(not WindowState.is_on_screen(Vector2i(-90000, -90000), Vector2i(800, 600)), "off-screen counted")

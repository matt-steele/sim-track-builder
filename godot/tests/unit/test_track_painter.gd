## Unit tests for ui/track_painter.gd.
extends "res://tests/unit_test.gd"

const Painter := preload("res://ui/track_painter.gd")
const MapCamera := preload("res://ui/map_camera.gd")

const POINTS := [Vector2(0, 0), Vector2(1, 0), Vector2(2, 0), Vector2(3, 0), Vector2(4, 0), Vector2(5, 0)]


func test_thin_keeps_every_nth_and_the_last_without_changing_the_input() -> void:
	var pts := PackedVector2Array(POINTS)
	var copy := Painter.thin(pts, 1)
	copy[0] = Vector2(9, 9)
	check(pts[0] == Vector2.ZERO, "stride 1 returned the input itself")
	check(Painter.thin(pts, 2) == PackedVector2Array([Vector2(0, 0), Vector2(2, 0), Vector2(4, 0), Vector2(5, 0)]), "stride 2")
	check(Painter.thin(pts, 5) == PackedVector2Array([Vector2(0, 0), Vector2(5, 0)]), "stride 5")


func test_to_pixels_converts_a_copy_and_bounds_the_count() -> void:
	var camera: RefCounted = MapCamera.new()
	camera.scale = 2.0
	var pts := PackedVector2Array(POINTS)
	var px := Painter.to_pixels(pts, camera, 100)
	check(px[5] == Vector2(10, 0) and pts[5] == Vector2(5, 0), "input changed or wrong pixels")
	check(Painter.to_pixels(pts, camera, 2).size() <= 4, "not thinned")


func test_drawing_helpers_run_on_a_canvas() -> void:
	var canvas: Control = add(Control.new())
	canvas.size = Vector2(200, 200)
	var camera: RefCounted = MapCamera.new()
	camera.scale = 1.0
	var calls := [0]
	canvas.draw.connect(func() -> void:
		calls[0] += 1
		Painter.fill_band(canvas, PackedVector2Array(POINTS), PackedVector2Array(POINTS), Color.RED)
		Painter.fill_band(canvas, PackedVector2Array(), PackedVector2Array(), Color.RED)
		Painter.draw_grid(canvas, camera, canvas.size, 50.0, 8.0, Color.WHITE)
		Painter.draw_grid(canvas, camera, canvas.size, 1.0, 8.0, Color.WHITE)
		Painter.draw_add_button(canvas, Vector2(50, 50), 10.0, 5.0, 2.0, Color.GREEN, Color.WHITE))
	canvas.queue_redraw()
	await tree.process_frame
	check(calls[0] >= 1, "did not draw")


func test_band_outline_is_a_visible_width() -> void:
	check(Painter.BAND_OUTLINE_PX > 0.0, "outline width")

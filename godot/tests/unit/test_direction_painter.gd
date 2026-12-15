## Unit tests for ui/direction_painter.gd.
extends "res://tests/unit_test.gd"

const DirectionPainter := preload("res://ui/direction_painter.gd")
const MapCamera := preload("res://ui/map_camera.gd")

## A 100 m road running east, then 100 m south (map y is south).
const BEND := [Vector2(0, 0), Vector2(100, 0), Vector2(100, 100)]


func test_spacing_widens_when_zoomed_out() -> void:
	check_near(DirectionPainter.spacing_for(10.0), DirectionPainter.ARROW_SPACING_M, "close up")
	check_near(DirectionPainter.spacing_for(0.5), DirectionPainter.ARROW_MIN_GAP_PX / 0.5, "far out")


func test_arrow_marks_are_spaced_along_the_road_in_driving_order() -> void:
	var marks := DirectionPainter.arrow_marks(PackedVector2Array(BEND), 40.0)
	check(marks.size() == 5, "count %d" % marks.size())
	check(marks[0]["at"].is_equal_approx(Vector2(20, 0)) and marks[0]["forward"].is_equal_approx(Vector2(1, 0)), "first")
	check(marks[3]["at"].is_equal_approx(Vector2(100, 40)) and marks[3]["forward"].is_equal_approx(Vector2(0, 1)), "after the bend")


func test_arrow_marks_skip_bad_input_and_repeated_points() -> void:
	check(DirectionPainter.arrow_marks(PackedVector2Array([Vector2.ZERO]), 40.0).is_empty(), "one point")
	check(DirectionPainter.arrow_marks(PackedVector2Array(BEND), 0.0).is_empty(), "no spacing")
	var repeated := PackedVector2Array([Vector2.ZERO, Vector2.ZERO, Vector2(10, 0)])
	check(DirectionPainter.arrow_marks(repeated, 10.0).size() == 1, "repeated point")


func test_chevron_points_forward_with_its_tails_either_side() -> void:
	var shape := DirectionPainter.chevron(Vector2.ZERO, Vector2(1, 0), 4.0, 2.0)
	check(shape[1].is_equal_approx(Vector2(2, 0)), "tip ahead")
	check(shape[0].is_equal_approx(Vector2(-2, -2)) and shape[2].is_equal_approx(Vector2(-2, 2)), "tails behind, left then right")


func test_draw_arrows_runs_close_up_and_far_out() -> void:
	for scale in [20.0, 0.2]:
		var canvas: Control = add(Control.new())
		canvas.size = Vector2(300, 200)
		var camera := MapCamera.new()
		camera.zoom_at(Vector2.ZERO, scale / camera.scale)
		canvas.draw.connect(func() -> void: DirectionPainter.draw_arrows(canvas, camera, PackedVector2Array(BEND), true))
		canvas.queue_redraw()
	await tree.process_frame
	check(true, "drawn")

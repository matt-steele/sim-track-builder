## Unit tests for ui/start_painter.gd.
extends "res://tests/unit_test.gd"

const StartPainter := preload("res://ui/start_painter.gd")
const MapCamera := preload("res://ui/map_camera.gd")

## A line 6 m across the road (left edge north, right edge south), travel east.
const LEFT := Vector2(0, -3)
const RIGHT := Vector2(0, 3)
const EAST := Vector2(1, 0)
## A grid slot's and a pit bay's `Vector2(length, width)` as a track saves them.
const SLOT_SIZE := Vector2(3.0, 2.0)
const BOX_SIZE := Vector2(6.0, 3.0)


## A start view like TrackSession.start_view() gives: `fits` of 12 slots fit.
func _start(fits: int) -> Dictionary:
	var slots: Array = []
	for i in fits:
		slots.append({"at": Vector2(-8.0 * (i + 1), 3.0 if i % 2 == 0 else -3.0), "forward": EAST})
	return {
		"left": LEFT, "right": RIGHT, "forward": EAST, "grid_slots": fits, "pit_boxes": fits,
		"full_slots": 12, "full_grid_m": 171.4, "chosen": true, "slots": slots,
		"boxes": [{"at": Vector2(20, 18), "forward": EAST}],
		"slot_size": SLOT_SIZE, "box_size": BOX_SIZE,
	}


## A canvas in the live tree that draws `start` through a camera `scale` pixels per metre.
func _drawn(start: Dictionary, scale: float) -> Control:
	var canvas: Control = add(Control.new())
	canvas.size = Vector2(400, 300)
	var camera := MapCamera.new()
	camera.fit(PackedVector2Array([LEFT, RIGHT]), canvas.size, 0.0)
	camera.zoom_at(canvas.size / 2.0, scale / camera.scale)
	canvas.draw.connect(func() -> void: StartPainter.draw_start(canvas, camera, start, true))
	canvas.queue_redraw()
	return canvas


func test_checker_squares_tile_the_line_in_rows_running_back() -> void:
	var squares := StartPainter.checker_squares(LEFT, RIGHT, EAST)
	var across := StartPainter.squares_across(LEFT, RIGHT)
	check(across == 6 and squares.size() == across * StartPainter.CHECKER_ROWS, "count")
	check(squares[0][0].is_equal_approx(LEFT), "first square starts at the left edge")
	check(squares[across - 1][1].is_equal_approx(RIGHT), "last square ends at the right edge")
	check_near(squares[across][0].x, -StartPainter.CHECKER_M, "second row sits behind the line")


func test_squares_across_is_at_least_one() -> void:
	check(StartPainter.squares_across(LEFT, LEFT) == 1, "zero-width line")


func test_is_dark_alternates_along_and_across() -> void:
	check(StartPainter.is_dark(0, 6) and not StartPainter.is_dark(1, 6), "along")
	check(not StartPainter.is_dark(6, 6) and StartPainter.is_dark(7, 6), "across")


func test_slot_mark_has_a_front_bar_legs_back_and_yellow_lines_either_side() -> void:
	var mark := StartPainter.slot_mark(Vector2(-8, 3), EAST, -3.0, 6.0, SLOT_SIZE)
	var bar: PackedVector2Array = mark["bar"]
	check_near(bar[0].distance_to(bar[1]), SLOT_SIZE.y, "bar width")
	check(bar[1].y > bar[0].y, "outer end is on the right (south) side")
	for leg: PackedVector2Array in mark["legs"]:
		check_near(leg[1].x - leg[0].x, -SLOT_SIZE.x, "leg runs back")
	var outside: PackedVector2Array = mark["position"][0]
	var inside: PackedVector2Array = mark["position"][1]
	check(outside[0].is_equal_approx(bar[1]) and inside[0].is_equal_approx(bar[0]), "lines start at the bar ends")
	check_near(outside[1].y - outside[0].y, StartPainter.POSITION_LINE_M, "outside line reaches outward")
	check_near(inside[1].y - inside[0].y, -StartPainter.POSITION_LINE_M, "inside line reaches inward")


func test_slot_mark_keeps_the_yellow_lines_on_the_road() -> void:
	var mark := StartPainter.slot_mark(Vector2(-8, -3), EAST, 3.0, 4.0, SLOT_SIZE)
	var outside: PackedVector2Array = mark["position"][0]
	check(outside[0].is_equal_approx(outside[1]), "outside line ran off a narrow road")
	var near_middle := StartPainter.slot_mark(Vector2(-8, -2), EAST, 2.0, 4.0, SLOT_SIZE)
	var inside: PackedVector2Array = near_middle["position"][1]
	check_near(inside[1].y - inside[0].y, 1.0, "inside line stops at the middle")


func test_lateral_of_measures_from_the_middle_leftward() -> void:
	check_near(StartPainter.lateral_of(Vector2(-8, -3), LEFT, RIGHT, EAST), 3.0, "left slot")
	check_near(StartPainter.lateral_of(Vector2(-8, 3), LEFT, RIGHT, EAST), -3.0, "right slot")


func test_count_text_adds_what_the_full_grid_needs_when_short() -> void:
	check(StartPainter.count_text(_start(12)) == "12 grid · 12 pits", "full")
	check(StartPainter.count_text(_start(4)) == "4 grid · 4 pits  (12 need 172 m)", "short")


func test_draw_start_runs_with_checkers_and_with_a_plain_line() -> void:
	var near := _drawn(_start(4), 20.0)
	var far := _drawn(_start(12), StartPainter.MIN_CHECKER_PX / 2.0)
	await tree.process_frame
	check(near.is_inside_tree() and far.is_inside_tree(), "canvas gone")


## `start` with a point-to-point track's separate finish line 100 m down the road.
func _with_finish(start: Dictionary) -> Dictionary:
	var out := start.duplicate()
	out["finish_left"] = LEFT + EAST * 100.0
	out["finish_right"] = RIGHT + EAST * 100.0
	out["finish_forward"] = EAST
	return out


func test_finish_line_is_empty_on_a_circuit_and_read_back_when_separate() -> void:
	check(StartPainter.finish_line(_start(4)).is_empty(), "a circuit has none of its own")
	var finish := StartPainter.finish_line(_with_finish(_start(4)))
	check(finish["left"] == LEFT + EAST * 100.0 and finish["right"] == RIGHT + EAST * 100.0, "ends")
	check(finish["forward"] == EAST, "forward")


func test_draw_start_draws_a_point_to_point_finish() -> void:
	var canvas := _drawn(_with_finish(_start(4)), 20.0)
	await tree.process_frame
	check(canvas.is_inside_tree(), "canvas gone")


func test_pixels_converts_through_the_camera() -> void:
	var camera := MapCamera.new()
	var out := StartPainter._pixels(PackedVector2Array([LEFT]), camera)
	check(out.size() == 1 and out[0].is_equal_approx(camera.to_view(LEFT)), "pixels")


func test_box_outline_is_a_closed_car_sized_bay_along_the_road() -> void:
	var outline := StartPainter.box_outline(Vector2(20, 18), EAST, BOX_SIZE)
	check(outline.size() == 5 and outline[0] == outline[4], "closed")
	check_near(outline[0].distance_to(outline[1]), BOX_SIZE.y, "width across")
	check_near(outline[1].distance_to(outline[2]), BOX_SIZE.x, "length along")
	check_near((outline[0] + outline[2]).x / 2.0, 20.0, "centred")


func test_box_sizes_set_the_marks_drawn() -> void:
	# A longer, wider slot and bay than the fallbacks change the geometry drawn from them.
	var wide := StartPainter.slot_mark(Vector2(-8, 3), EAST, -3.0, 6.0, Vector2(5.0, 3.5))
	check_near((wide["bar"] as PackedVector2Array)[0].distance_to((wide["bar"] as PackedVector2Array)[1]), 3.5, "bar width follows")
	check_near(((wide["legs"] as Array)[0] as PackedVector2Array)[1].x - ((wide["legs"] as Array)[0] as PackedVector2Array)[0].x, -5.0, "legs follow")
	var bay := StartPainter.box_outline(Vector2(20, 18), EAST, Vector2(9.0, 4.0))
	check_near(bay[0].distance_to(bay[1]), 4.0, "bay width follows")
	check_near(bay[1].distance_to(bay[2]), 9.0, "bay length follows")


func test_draw_start_uses_the_start_views_sizes_or_falls_back() -> void:
	var sized := _start(2)
	sized["slot_size"] = Vector2(4.0, 2.5)
	sized["box_size"] = Vector2(8.0, 4.0)
	var plain := _start(2)
	plain.erase("slot_size")
	var canvases := [_drawn(sized, 20.0), _drawn(plain, 20.0)]
	await tree.process_frame
	check(canvases.all(func(c: Control) -> bool: return c.is_inside_tree()), "drawn with and without sizes")

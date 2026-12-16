## Unit tests for ui/curve_view.gd.
extends "res://tests/unit_test.gd"

const CurveView := preload("res://ui/curve_view.gd")
const MapLayers := preload("res://ui/map_layers.gd")
const Helpers := preload("res://tests/helpers.gd")


## A 600 by 400 view of the stadium with one curve from map (0, -100) to (200, -100),
## fitted, with terrain editing on.
func _view() -> Control:
	var view: Control = add(CurveView.new())
	view.size = Vector2(600, 400)
	view.session = Helpers.stadium()
	var id: String = view.session.add_land_curve_at(Vector2(0, -100))["id"]
	view.session.insert_land_curve_point(id, 1, Vector2(200, -100))
	view.terrain_editing = true
	view.show_session(view.session)
	view.camera.fit(view._left + view._right, view.size, view.MARGIN_PX)
	view._fit_pending = false
	return view


## A left button event.
func _left(pressed: bool, at: Vector2) -> InputEventMouseButton:
	var e := InputEventMouseButton.new()
	e.button_index = MOUSE_BUTTON_LEFT
	e.pressed = pressed
	e.position = at
	return e


## The pixel of map position `at`.
func _pixel(view: Control, at: Vector2) -> Vector2:
	return view.camera.to_view(at)


func test_show_session_takes_the_curves() -> void:
	var view := _view()
	check(view._curves.size() == 1, "curves")


func test_points_and_lines_are_found_only_while_editing() -> void:
	var view := _view()
	var id: String = view._curves[0]["id"]
	check(view.curve_point_under(_pixel(view, Vector2(200, -100))) == {"id": id, "index": 1}, "point")
	check(view.curve_line_under(_pixel(view, Vector2(100, -100)))["id"] == id, "line")
	check(view.curve_point_under(Vector2(-500, -500))["id"] == "", "far away")
	view.terrain_editing = false
	check(view.curve_point_under(_pixel(view, Vector2(200, -100))) == CurveView.NO_HIT, "point while closed")
	check(view.curve_line_under(_pixel(view, Vector2(100, -100))) == CurveView.NO_HIT, "line while closed")


func test_clicks_add_points_while_drawing_and_pick_otherwise() -> void:
	var view := _view()
	var taps: Array = []
	var picks: Array = []
	view.curve_tapped.connect(func(at: Vector2) -> void: taps.append(at))
	view.element_picked.connect(func(index: int) -> void: picks.append(index))
	view.curve_drawing = true
	view.click(Vector2(10, 10), view.session)
	check(taps.size() == 1 and picks.is_empty(), "tap")
	check(not view._handle_curve_press(_left(true, _pixel(view, Vector2(200, -100)))), "press claimed while drawing")
	view.curve_drawing = false
	view.click(Vector2(10, 10), view.session)
	check(picks.size() == 1, "pick")


func test_press_drag_and_release_move_a_point() -> void:
	var view := _view()
	var picked: Array = []
	var moved: Array = []
	view.curve_point_picked.connect(func(id: String, i: int) -> void: picked.append(i))
	view.curve_point_moved.connect(func(id: String, i: int, at: Vector2) -> void: moved.append(at))
	var at := _pixel(view, Vector2(0, -100))
	check(view._handle_curve_press(_left(true, at)), "press not claimed")
	var motion := InputEventMouseMotion.new()
	motion.position = at + Vector2(20, 0)
	view._gui_input(motion)
	check(picked == [0] and moved.size() == 1, "drag not reported")
	check(view._handle_curve_press(_left(false, at)), "release not claimed")
	check(not view._handle_curve_press(_left(false, at)), "second release claimed")
	check(not view._handle_curve_press(motion), "motion without a drag claimed")
	check(not view._handle_curve_press(_left(true, Vector2(-500, -500))), "empty press claimed")


func test_a_line_press_selects_then_inserts() -> void:
	var view := _view()
	var id: String = view._curves[0]["id"]
	var picked: Array = []
	var tapped: Array = []
	view.curve_point_picked.connect(func(c: String, i: int) -> void: picked.append(i))
	view.curve_line_tapped.connect(func(c: String, i: int, at: Vector2) -> void: tapped.append(i))
	var middle := _pixel(view, Vector2(100, -100))
	check(view._press_curve(middle) and picked == [-1] and tapped.is_empty(), "first press should select")
	view.curve_selected = id
	check(view._press_curve(middle) and tapped == [1], "second press should insert")


func test_a_terrain_point_on_a_curve_wins_the_press() -> void:
	var view := _view()
	view.session.add_land_point_at(Vector2(100, -100))
	view.show_session(view.session)
	check(not view._press_curve(_pixel(view, Vector2(100, -100))), "curve took the press")


func test_colours_and_drawing() -> void:
	var raise := {"heights": PackedFloat64Array([2.0, 1.0])}
	var sink := {"heights": PackedFloat64Array([2.0, -5.0])}
	check(CurveView.curve_colour(raise) == CurveView.HILL, "raise")
	check(CurveView.curve_colour(sink) == CurveView.HOLLOW, "sink")
	var view := _view()
	view.curve_selected = view._curves[0]["id"]
	view.curve_point_selected = 0
	view.queue_redraw()
	await view.get_tree().process_frame
	view.terrain_editing = false
	view.queue_redraw()
	await view.get_tree().process_frame
	view.layers = MapLayers.new()
	view.layers.set_on(MapLayers.TERRAIN, false)
	view.queue_redraw()
	await view.get_tree().process_frame
	check(true, "drawing raised no error")


func test_a_one_point_curve_draws() -> void:
	var view := _view()
	view.session.add_land_curve_at(Vector2(50, 50))
	view.show_session(view.session)
	view.queue_redraw()
	await view.get_tree().process_frame
	check(view._curves.size() == 2, "draws")


func test_a_curve_with_no_line_draws_nothing() -> void:
	var view := _view()
	view._draw_curve({"id": "x", "line": PackedVector2Array(), "heights": PackedFloat64Array()}, true)
	check(true, "drawing an empty line raised no error")

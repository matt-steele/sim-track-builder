## Unit tests for ui/line_view.gd.
extends "res://tests/unit_test.gd"

const LineView := preload("res://ui/line_view.gd")
const Helpers := preload("res://tests/helpers.gd")


## A 600 by 400 view showing the stadium and its racing line, fitted, with editing on.
func _view() -> Control:
	var view: Control = add(LineView.new())
	view.size = Vector2(600, 400)
	view.session = Helpers.stadium()
	view.show_session(view.session)
	view.camera.fit(view._left + view._right, view.size, view.MARGIN_PX)
	view._fit_pending = false
	view.line_editing = true
	return view


## A left button event.
func _left(pressed: bool, at: Vector2) -> InputEventMouseButton:
	var e := InputEventMouseButton.new()
	e.button_index = MOUSE_BUTTON_LEFT
	e.pressed = pressed
	e.position = at
	return e


## A mouse motion event.
func _motion(at: Vector2) -> InputEventMouseMotion:
	var e := InputEventMouseMotion.new()
	e.position = at
	e.relative = Vector2(5, 0)
	return e


## The pixel position of the view's first racing line point.
func _first_point_pixel(view: Control) -> Vector2:
	return view.camera.to_view(view._points[0]["at"])


func test_show_session_takes_the_line_and_its_points() -> void:
	var view := _view()
	check(view._line.size() > 100 and view._points.size() >= 5, "line or points")


func test_metres_and_point_under() -> void:
	var view := _view()
	check_near(view.metres(view.camera.scale * 3.0), 3.0, "metres")
	check(view.point_under(_first_point_pixel(view)) == view._points[0]["id"], "point under")
	check(view.point_under(Vector2(-500, -500)) == "", "point far away")
	view.line_editing = false
	check(view.point_under(_first_point_pixel(view)) == "", "picked while not editing")


func test_click_adds_while_adding_and_picks_otherwise() -> void:
	var view := _view()
	var taps: Array = []
	var picks: Array = []
	view.line_tapped.connect(func(at: Vector2) -> void: taps.append(at))
	view.element_picked.connect(func(index: int) -> void: picks.append(index))
	view.line_adding = true
	view.click(Vector2(10, 10), view.session)
	check(taps.size() == 1 and taps[0].is_equal_approx(view.camera.to_map(Vector2(10, 10))), "tap")
	view.line_adding = false
	view.click(Vector2(10, 10), view.session)
	check(picks.size() == 1 and taps.size() == 1, "pick")


func test_pressing_a_point_claims_the_drag() -> void:
	var view := _view()
	var picked: Array = []
	var moved: Array = []
	view.line_point_picked.connect(func(id: String) -> void: picked.append(id))
	view.line_point_moved.connect(func(id: String, at: Vector2) -> void: moved.append([id, at]))
	var at := _first_point_pixel(view)
	var offset_before: Vector2 = view.camera.offset
	view._gui_input(_left(true, at))
	view._gui_input(_motion(at + Vector2(5, 0)))
	view._gui_input(_left(false, at + Vector2(5, 0)))
	check(picked == [view._points[0]["id"]], "picked")
	check(moved.size() == 1 and moved[0][0] == view._points[0]["id"], "moved")
	check(view.camera.offset == offset_before and view._drag_id == "", "panned or still dragging")


func test_a_drag_off_the_points_still_pans() -> void:
	var view := _view()
	var offset_before: Vector2 = view.camera.offset
	view._gui_input(_left(true, Vector2(-500, -500)))
	check(view._drag_id == "", "claimed a drag off the points")
	view._gui_input(_motion(Vector2(-480, -500)))
	view._gui_input(_left(false, Vector2(-480, -500)))
	check(view.camera.offset != offset_before, "did not pan")


func test_kind_colour_falls_back_for_unknown_kinds() -> void:
	check(LineView.kind_colour("apex") == LineView.KIND_COLOURS["apex"], "apex")
	check(LineView.kind_colour("other") == LineView.KIND_COLOURS["point"], "fallback")


func test_draw_overlays_runs_with_and_without_editing() -> void:
	var view := _view()
	view.line_selected = view._points[0]["id"]
	view.session.move_line_point(view._points[0]["id"], view._points[0]["at"] + Vector2(1, 0))
	view.show_session(view.session)
	view.queue_redraw()
	await view.get_tree().process_frame
	view.line_editing = false
	view.queue_redraw()
	await view.get_tree().process_frame
	check(view._line.size() > 0, "line gone")

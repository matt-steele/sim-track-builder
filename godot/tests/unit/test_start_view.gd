## Unit tests for ui/start_view.gd.
extends "res://tests/unit_test.gd"

const StartView := preload("res://ui/start_view.gd")
const Helpers := preload("res://tests/helpers.gd")


## A 600 by 400 view showing the stadium, fitted; with `chosen` its first straight is the start.
func _view(chosen: bool) -> Control:
	var view: Control = add(StartView.new())
	view.size = Vector2(600, 400)
	view.session = Helpers.stadium()
	if chosen:
		view.session.set_start_element(0)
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


## A mouse motion event.
func _motion(at: Vector2) -> InputEventMouseMotion:
	var e := InputEventMouseMotion.new()
	e.position = at
	e.relative = Vector2(5, 0)
	return e


## The pixel at the middle of the start line.
func _line_pixel(view: Control) -> Vector2:
	return view.camera.to_view((view._start["left"] + view._start["right"]) / 2.0)


func test_show_session_takes_the_start_view() -> void:
	var view := _view(false)
	check(view._draws_start() and not view._start["chosen"], "automatic start on a circuit")
	check(view._start["slots"].size() == view._start["grid_slots"], "slots")


func test_a_point_to_point_track_brings_its_finish_line() -> void:
	var s := Helpers.stadium()
	check(not s.start_view().has("finish_left"), "a circuit's start is its finish")
	check(s.set_point_to_point(true) == "", "refused")
	var view: Control = add(StartView.new())
	view.show_session(s)
	var start: Dictionary = view._start
	check(view._draws_start() and start.has("finish_left") and start.has("finish_right"), "finish line")
	check(start["finish_left"].distance_to(start["left"]) > 50.0, "finish down the road")
	check(is_equal_approx(start["finish_forward"].length(), 1.0), "unit forward")


func test_an_open_layout_has_no_start_to_draw() -> void:
	var view: Control = add(StartView.new())
	view.show_session(TrackSession.new())
	check(not view._draws_start(), "open layout start")


func test_start_line_under_grabs_chosen_and_automatic_lines() -> void:
	var auto := _view(false)
	check(auto.start_line_under(_line_pixel(auto)), "missed the automatic line")
	var view := _view(true)
	check(view.start_line_under(_line_pixel(view)), "missed the line")
	check(not view.start_line_under(Vector2(-500, -500)), "grabbed far away")


func test_pressing_the_line_claims_the_drag() -> void:
	var view := _view(true)
	var moved: Array = []
	view.start_line_moved.connect(func(at: Vector2) -> void: moved.append(at))
	var at := _line_pixel(view)
	var offset_before: Vector2 = view.camera.offset
	view._gui_input(_left(true, at))
	view._gui_input(_motion(at + Vector2(5, 0)))
	view._gui_input(_left(false, at + Vector2(5, 0)))
	check(moved.size() == 1 and moved[0].is_equal_approx(view.camera.to_map(at + Vector2(5, 0))), "moved")
	check(view.camera.offset == offset_before and not view._dragging_start, "panned or still dragging")


func test_a_drag_off_the_line_still_pans() -> void:
	var view := _view(true)
	var offset_before: Vector2 = view.camera.offset
	view._gui_input(_left(true, Vector2(-500, -500)))
	check(not view._dragging_start, "claimed a drag off the line")
	view._gui_input(_motion(Vector2(-480, -500)))
	view._gui_input(_left(false, Vector2(-480, -500)))
	check(view.camera.offset != offset_before, "did not pan")


func test_draw_overlays_runs_with_and_without_a_start() -> void:
	var view := _view(true)
	view.queue_redraw()
	await tree.process_frame
	view.show_session(TrackSession.new())
	view.queue_redraw()
	await tree.process_frame
	check(view._start.is_empty(), "start on an open layout")

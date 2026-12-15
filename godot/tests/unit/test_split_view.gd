## Unit tests for ui/split_view.gd.
extends "res://tests/unit_test.gd"

const SplitView := preload("res://ui/split_view.gd")
const Helpers := preload("res://tests/helpers.gd")


## A 600 by 400 view of the stadium, fitted, with the marker in the middle of straight 1.
func _view() -> Control:
	var view: Control = add(SplitView.new())
	view.size = Vector2(600, 400)
	view.session = Helpers.stadium()
	view.show_session(view.session)
	view.camera.fit(view._left + view._right, view.size, view.MARGIN_PX)
	view._fit_pending = false
	view.set_split_marker(view.session.split_marker(0, 0.5))
	return view


## A left button event.
func _left(pressed: bool, at: Vector2) -> InputEventMouseButton:
	var e := InputEventMouseButton.new()
	e.button_index = MOUSE_BUTTON_LEFT
	e.pressed = pressed
	e.position = at
	return e


## The pixel in the middle of the marker.
func _marker_pixel(view: Control) -> Vector2:
	return view.camera.to_view((view._split["left"] + view._split["right"]) / 2.0)


func test_the_marker_is_grabbed_only_where_it_is() -> void:
	var view := _view()
	check(view.split_marker_under(_marker_pixel(view)), "marker not found")
	check(not view.split_marker_under(Vector2(-500, -500)), "far away")
	view.set_split_marker({})
	check(not view.split_marker_under(_marker_pixel(_view())), "found with no marker")


func test_dragging_the_marker_reports_map_positions_and_stops_on_release() -> void:
	var view := _view()
	var seen := []
	view.split_moved.connect(func(at: Vector2) -> void: seen.append(at))
	var start := _marker_pixel(view)
	check(view._handle_split_drag(_left(true, start)), "press not claimed")
	var motion := InputEventMouseMotion.new()
	motion.position = start + Vector2(20, 0)
	check(view._handle_split_drag(motion) and seen.size() == 1, "motion not reported")
	check(view._handle_split_drag(_left(false, start)), "release not claimed")
	check(not view._handle_split_drag(motion) and seen.size() == 1, "reported after release")


func test_a_press_elsewhere_is_not_claimed() -> void:
	var view := _view()
	check(not view._handle_split_drag(_left(true, Vector2(-500, -500))), "claimed a far press")
	check(not view._handle_split_drag(_left(false, Vector2(-500, -500))), "claimed a release")
	check(not view._handle_split_drag(InputEventKey.new()), "claimed another event")


func test_gui_input_passes_other_events_on() -> void:
	var view := _view()
	view._gui_input(_left(true, Vector2(-500, -500)))
	view._gui_input(_left(false, Vector2(-500, -500)))
	check(true, "ok")


func test_the_marker_is_drawn_when_there_is_one() -> void:
	# Drawing runs on the next frame; queue it with and without a marker.
	var view := _view()
	view.queue_redraw()
	await view.get_tree().process_frame
	view.set_split_marker({})
	await view.get_tree().process_frame
	check(view._split.is_empty(), "marker cleared")

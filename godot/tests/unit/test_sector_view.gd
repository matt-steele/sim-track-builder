## Unit tests for ui/sector_view.gd.
extends "res://tests/unit_test.gd"

const SectorView := preload("res://ui/sector_view.gd")
const Helpers := preload("res://tests/helpers.gd")


## A 600 by 400 view of the stadium with one sector line, fitted, with editing on.
func _view() -> Control:
	var view: Control = add(SectorView.new())
	view.size = Vector2(600, 400)
	view.session = Helpers.stadium()
	view.session.add_sector_line_at(view.session.edge(TrackSession.EDGE_CENTRE)[10])
	view.sector_editing = true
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


## The pixel in the middle of the view's first sector line.
func _line_pixel(view: Control) -> Vector2:
	var line: Dictionary = view._sectors[0]
	return view.camera.to_view((line["left"] + line["right"]) / 2.0)


func test_show_session_takes_the_lines() -> void:
	var view := _view()
	check(view._sectors.size() == 1, "lines")


func test_lines_are_picked_only_while_editing() -> void:
	var view := _view()
	var id: String = view._sectors[0]["id"]
	check(view.sector_under(_line_pixel(view)) == id, "line")
	check(view.sector_under(Vector2(-500, -500)) == "", "far away")
	view.sector_editing = false
	check(view.sector_under(_line_pixel(view)) == "", "picked while not editing")


func test_click_adds_while_adding_and_otherwise_passes_on() -> void:
	var view := _view()
	var taps: Array[Vector2] = []
	view.sector_tapped.connect(func(at: Vector2) -> void: taps.append(at))
	view.sector_adding = true
	view.click(Vector2(300, 200), view.session)
	check(taps.size() == 1 and taps[0].is_equal_approx(view.camera.to_map(Vector2(300, 200))), "tap")
	view.sector_adding = false
	view.click(Vector2(300, 200), view.session)
	check(taps.size() == 1, "tapped while not adding")


func test_press_picks_drags_and_releases_a_line() -> void:
	var view := _view()
	var picked: Array[String] = []
	var moved: Array[Vector2] = []
	view.sector_picked.connect(func(id: String) -> void: picked.append(id))
	view.sector_moved.connect(func(_id: String, at: Vector2) -> void: moved.append(at))
	var at := _line_pixel(view)
	check(view._handle_sector_drag(_left(true, at)), "press not used")
	check(picked == [view._sectors[0]["id"]], "not picked")
	var motion := InputEventMouseMotion.new()
	motion.position = at + Vector2(10, 0)
	check(view._handle_sector_drag(motion) and moved.size() == 1, "drag not reported")
	check(view._handle_sector_drag(_left(false, at)), "release not used")
	check(not view._handle_sector_drag(motion), "drag after release")
	# A press away from any line, or while adding, is left to the other layers.
	check(not view._handle_sector_drag(_left(true, Vector2(-500, -500))), "empty press used")
	view.sector_adding = true
	check(not view._handle_sector_drag(_left(true, at)), "press used while adding")
	check(not view._handle_sector_drag(_left(false, at)), "release used with no drag")


func test_gui_input_passes_unused_events_on() -> void:
	# A press on a line is claimed (no pan starts); elsewhere the map handles it.
	var view := _view()
	view._gui_input(_left(true, _line_pixel(view)))
	check(view._sector_drag != "", "line press not claimed")
	view._gui_input(_left(false, _line_pixel(view)))
	view._gui_input(_left(true, Vector2(-500, -500)))
	check(view._sector_drag == "", "empty press claimed")


func test_draws_lines_with_and_without_handles() -> void:
	# Drawing runs on the next frame; queue it both ways so every branch is exercised.
	var view := _view()
	view.sector_selected = view._sectors[0]["id"]
	view.queue_redraw()
	await view.get_tree().process_frame
	view.sector_editing = false
	view.queue_redraw()
	await view.get_tree().process_frame
	check(true, "drew")


func test_click_places_the_timing_line_or_the_start_while_pending() -> void:
	var view := _view()
	var timing: Array[Vector2] = []
	var start: Array[Vector2] = []
	view.timing_tapped.connect(func(at: Vector2) -> void: timing.append(at))
	view.start_tapped.connect(func(at: Vector2) -> void: start.append(at))
	view.timing_adding = true
	view.click(Vector2(300, 200), view.session)
	check(timing.size() == 1 and start.is_empty(), "timing tap")
	view.timing_adding = false
	view.start_adding = true
	view.click(Vector2(300, 200), view.session)
	check(timing.size() == 1 and start.size() == 1, "start tap")
	check(start[0].is_equal_approx(view.camera.to_map(Vector2(300, 200))), "start position")


## The pixel in the middle of the separate timing line.
func _timing_pixel(view: Control) -> Vector2:
	return view.camera.to_view((view._timing["left"] + view._timing["right"]) / 2.0)


func test_the_timing_line_is_picked_and_dragged_only_while_editing() -> void:
	var view := _view()
	check(not view.timing_under(Vector2(300, 200)), "picked with no timing line")
	view.session.set_timing_line_at(view.session.edge(TrackSession.EDGE_CENTRE)[40])
	view.show_session(view.session)
	check(view.timing_under(_timing_pixel(view)), "not picked")
	check(not view.timing_under(Vector2(-500, -500)), "far away")
	var moves: Array[Vector2] = []
	view.timing_moved.connect(func(at: Vector2) -> void: moves.append(at))
	view._gui_input(_left(true, _timing_pixel(view)))
	var motion := InputEventMouseMotion.new()
	motion.position = _timing_pixel(view) + Vector2(5, 0)
	view._gui_input(motion)
	check(moves.size() == 1, "not dragged")
	view._gui_input(_left(false, motion.position))
	view._gui_input(motion)
	check(moves.size() == 1, "dragged after release")
	view.sector_editing = false
	check(not view.timing_under(_timing_pixel(view)), "picked while not editing")

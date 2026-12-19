## Unit tests for ui/wall_view.gd.
extends "res://tests/unit_test.gd"

const WallView := preload("res://ui/wall_view.gd")
const Helpers := preload("res://tests/helpers.gd")


## A 600 by 400 view of the stadium with one wall, fitted, with wall editing on.
func _view() -> Control:
	var view: Control = add(WallView.new())
	view.size = Vector2(600, 400)
	view.session = Helpers.stadium()
	var centre: PackedVector2Array = view.session.edge(0)
	view.session.add_wall_between("tyreWall", centre[2], centre[centre.size() / 4], true)
	view.wall_editing = true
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


## The pixel at point `index` of the view's first wall (-1 for its end).
func _wall_pixel(view: Control, index: int) -> Vector2:
	var line: PackedVector2Array = view._walls[0]["points"]
	return view.camera.to_view(line[index if index >= 0 else line.size() - 1])


func test_show_session_takes_the_walls() -> void:
	var view := _view()
	check(view._walls.size() == 1 and view._walls[0]["kind"] == "tyreWall", "walls")


func test_handles_and_walls_are_picked_only_while_editing() -> void:
	var view := _view()
	var id: String = view._walls[0]["id"]
	check(view.wall_handle_under(_wall_pixel(view, 0)) == id + "/start", "start handle")
	check(view.wall_handle_under(_wall_pixel(view, -1)) == id + "/end", "end handle")
	var middle: int = view._walls[0]["points"].size() / 2
	check(view.wall_under(_wall_pixel(view, middle)) == id, "wall")
	check(view.wall_under(Vector2(-500, -500)) == "", "far away")
	view.wall_editing = false
	check(view.wall_handle_under(_wall_pixel(view, 0)) == "", "handle picked while not editing")
	check(view.wall_under(_wall_pixel(view, middle)) == "", "wall picked while not editing")


func test_click_adds_while_adding_and_picks_otherwise() -> void:
	var view := _view()
	var taps: Array = []
	var picks: Array = []
	view.wall_tapped.connect(func(at: Vector2) -> void: taps.append(at))
	view.element_picked.connect(func(index: int) -> void: picks.append(index))
	view.wall_adding = true
	view.click(Vector2(10, 10), view.session)
	check(taps.size() == 1 and picks.is_empty(), "tap")
	view.wall_adding = false
	view.click(Vector2(10, 10), view.session)
	check(picks.size() == 1, "pick")


func test_press_drag_and_release_move_an_end() -> void:
	var view := _view()
	var picked: Array = []
	var moved: Array = []
	view.wall_picked.connect(func(id: String) -> void: picked.append(id))
	view.wall_handle_moved.connect(func(handle: String, at: Vector2) -> void: moved.append(handle))
	var at := _wall_pixel(view, -1)
	check(view._handle_wall_drag(_left(true, at)), "press not claimed")
	var motion := InputEventMouseMotion.new()
	motion.position = at + Vector2(20, 0)
	view._gui_input(motion)
	check(picked == [view._walls[0]["id"]] and moved.size() == 1, "drag not reported")
	check(moved[0].ends_with("/end"), "wrong handle")
	check(view._handle_wall_drag(_left(false, at)), "release not claimed")
	check(not view._handle_wall_drag(_left(false, at)), "second release claimed")
	check(not view._handle_wall_drag(_left(true, Vector2(-500, -500))), "empty press claimed")
	check(not view._handle_wall_drag(motion), "motion without a drag claimed")


func test_a_press_on_a_wall_selects_it_without_a_drag() -> void:
	var view := _view()
	var picked: Array = []
	view.wall_picked.connect(func(id: String) -> void: picked.append(id))
	var middle: int = view._walls[0]["points"].size() / 2
	check(view._handle_wall_drag(_left(true, _wall_pixel(view, middle))), "press not claimed")
	check(picked.size() == 1 and view._wall_drag == "", "not picked, or dragging")
	check(not view._handle_wall_drag(_left(false, Vector2.ZERO)), "release claimed")


func test_colours_and_drawing() -> void:
	check(WallView.wall_colour("armco") == WallView.WALL_COLOURS["armco"], "kind colour")
	check(WallView.wall_colour("hedge") == Color.WHITE, "unknown colour")
	var view := _view()
	view.wall_selected = view._walls[0]["id"]
	view.wall_adding = true
	view.wall_has_first = true
	view.queue_redraw()
	await view.get_tree().process_frame
	view.wall_editing = false
	view._walls.append({"id": "w9", "points": PackedVector2Array(), "kind": "armco", "thickness": 0.3})
	view.queue_redraw()
	await view.get_tree().process_frame
	check(true, "drawing raised no error")


func test_a_dragged_end_lights_the_road_it_follows() -> void:
	var view := _view()
	var id: String = view._walls[0]["id"]
	check(view.session.wall_follow(id + "/end").has("stretch"), "no stretch for a real handle")
	check(view.session.wall_follow("w99/end").is_empty(), "stretch for an unknown handle")
	check(view.follow_pixels().is_empty(), "lit with no drag")
	view._wall_drag = "w99/end"
	check(view.follow_pixels().is_empty(), "lit for an unknown handle")
	view._wall_drag = id + "/end"
	var lit: PackedVector2Array = view.follow_pixels()
	check(lit.size() > 2, "no road lit during a drag")
	var wall_end: Vector2 = view.camera.to_view(view._walls[0]["points"][-1])
	check(lit[lit.size() - 1].distance_to(wall_end) < 20.0, "ring not at the end")
	view.queue_redraw()


func test_point_handles_parse_and_end_handles_do_not() -> void:
	check(WallView.parse_point_handle("w1/p3") == {"id": "w1", "index": 3}, "point handle")
	check(WallView.parse_point_handle("w1/start").is_empty(), "start handle")
	check(WallView.parse_point_handle("w1/px").is_empty(), "junk index")
	check(WallView.parse_point_handle("").is_empty(), "empty")


func test_a_click_adds_a_curve_point_while_adding_one() -> void:
	var view := _view()
	var taps: Array = []
	view.wall_point_tapped.connect(func(at: Vector2) -> void: taps.append(at))
	view.wall_point_adding = true
	view.click(Vector2(100, 100), view.session)
	check(taps.size() == 1, "taps: %d" % taps.size())


func test_a_curve_point_is_picked_and_right_click_removes_it() -> void:
	var view := _view()
	var id: String = view._walls[0]["id"]
	var line: PackedVector2Array = view._walls[0]["points"]
	view.session.add_wall_point_at(id, line[line.size() / 2])
	view.show_session(view.session)
	var point: Vector2 = view.camera.to_view(view._walls[0]["curve_points"][0])
	check(view.wall_handle_under(point) == id + "/p0", "point handle")
	var removed: Array = []
	view.wall_point_removed.connect(func(handle: String) -> void: removed.append(handle))
	var e := InputEventMouseButton.new()
	e.button_index = MOUSE_BUTTON_RIGHT
	e.pressed = true
	e.position = point
	view._gui_input(e)
	check(removed == [id + "/p0"], "removed: %s" % [removed])
	e.position = _wall_pixel(view, 0)
	view._gui_input(e)
	check(removed.size() == 1, "an end handle was removed")


func test_clicks_while_drawing_report_and_the_draft_is_drawn() -> void:
	var view := _view()
	var taps: Array = []
	view.wall_tapped.connect(func(at: Vector2) -> void: taps.append(at))
	view.wall_drawing = true
	view.wall_draft = PackedVector2Array([Vector2(0, 0), Vector2(20, 0)])
	view.click(Vector2(10, 10), view.session)
	check(taps.size() == 1, "tap while drawing")
	# A press on a handle does not start a drag while drawing.
	check(not view._handle_wall_drag(_left(true, _wall_pixel(view, 0))), "press claimed while drawing")
	check(view.draft_pixels().size() == 2, "draft pixels")
	view.wall_drawing = false
	check(view.draft_pixels().is_empty(), "draft drawn while not drawing")

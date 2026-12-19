## Unit tests for ui/edge_view.gd.
extends "res://tests/unit_test.gd"

const EdgeView := preload("res://ui/edge_view.gd")
const Helpers := preload("res://tests/helpers.gd")


## A 600 by 400 view of the stadium with one edge point on the left edge, edge editing on.
func _view() -> Control:
	var view: Control = add(EdgeView.new())
	view.size = Vector2(600, 400)
	view.session = Helpers.stadium()
	var edge: PackedVector2Array = view.session.edge(0)
	view.session.add_edge_trim_at(edge[40] + Vector2(0, -2))
	view.edge_editing = true
	view.show_session(view.session)
	view.camera.fit(view._left + view._right, view.size, view.MARGIN_PX)
	view._fit_pending = false
	return view


## A mouse button event.
func _button(index: MouseButton, pressed: bool, at: Vector2) -> InputEventMouseButton:
	var e := InputEventMouseButton.new()
	e.button_index = index
	e.pressed = pressed
	e.position = at
	return e


## The pixel of the view's first edge point.
func _point_pixel(view: Control) -> Vector2:
	return view.camera.to_view(view._edge_trims[0]["at"])


func test_show_session_takes_the_points_and_picks_only_while_editing() -> void:
	var view := _view()
	check(view._edge_trims.size() == 1, "points")
	check(view.edge_point_under(_point_pixel(view)) == 0, "point")
	check(view.edge_point_under(Vector2(-500, -500)) == -1, "far away")
	view.edge_editing = false
	check(view.edge_point_under(_point_pixel(view)) == -1, "picked while not editing")


func test_a_click_adds_while_adding_and_otherwise_falls_through() -> void:
	var view := _view()
	var taps: Array = []
	view.edge_tapped.connect(func(at: Vector2) -> void: taps.append(at))
	view.edge_adding = true
	view.click(Vector2(100, 100), view.session)
	check(taps.size() == 1, "taps: %d" % taps.size())
	view.edge_adding = false
	view.click(Vector2(100, 100), view.session)
	check(taps.size() == 1, "tapped while not adding")


func test_a_point_is_dragged_and_right_click_removes_it() -> void:
	var view := _view()
	var moves: Array = []
	var removed: Array = []
	view.edge_point_moved.connect(func(index: int, at: Vector2) -> void: moves.append([index, at]))
	view.edge_point_removed.connect(func(index: int) -> void: removed.append(index))
	var pixel := _point_pixel(view)
	view._gui_input(_button(MOUSE_BUTTON_LEFT, true, pixel))
	var motion := InputEventMouseMotion.new()
	motion.position = pixel + Vector2(5, 0)
	view._gui_input(motion)
	check(moves.size() == 1 and moves[0][0] == 0, "moves: %s" % [moves])
	view._gui_input(_button(MOUSE_BUTTON_LEFT, false, pixel))
	view._gui_input(motion)
	check(moves.size() == 1, "moved after release")
	view._gui_input(_button(MOUSE_BUTTON_RIGHT, true, pixel))
	check(removed == [0], "removed: %s" % [removed])
	view._gui_input(_button(MOUSE_BUTTON_RIGHT, true, Vector2(-500, -500)))
	check(removed.size() == 1, "removed a point that was not there")
	view.edge_adding = true
	view._gui_input(_button(MOUSE_BUTTON_LEFT, true, pixel))
	check(view._edge_drag == -1, "dragging while adding")

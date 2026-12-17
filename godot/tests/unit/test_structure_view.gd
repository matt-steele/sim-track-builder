## Unit tests for ui/structure_view.gd.
extends "res://tests/unit_test.gd"

const StructureView := preload("res://ui/structure_view.gd")
const MapLayers := preload("res://ui/map_layers.gd")
const Helpers := preload("res://tests/helpers.gd")


## A 600 by 400 view of the stadium with one structure, fitted, with structure editing on.
func _view() -> Control:
	var view: Control = add(StructureView.new())
	view.size = Vector2(600, 400)
	view.session = Helpers.stadium()
	view.session.add_structure_at("building", Vector2(150, 50))
	view.structure_editing = true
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


## The pixel at the view's first structure.
func _pixel(view: Control) -> Vector2:
	return view.camera.to_view(view._structures[0]["at"])


func test_show_session_takes_the_structures() -> void:
	var view := _view()
	check(view._structures.size() == 1, "structures")


func test_structure_under_picks_only_while_editing() -> void:
	var view := _view()
	check(view.structure_under(_pixel(view)) == view._structures[0]["id"], "structure")
	check(view.structure_under(Vector2(-500, -500)) == "", "far away")
	view.structure_editing = false
	check(view.structure_under(_pixel(view)) == "", "picked while not editing")


func test_click_adds_while_adding_and_picks_otherwise() -> void:
	var view := _view()
	var taps: Array = []
	var picks: Array = []
	view.structure_tapped.connect(func(at: Vector2) -> void: taps.append(at))
	view.element_picked.connect(func(index: int) -> void: picks.append(index))
	view.structure_adding = true
	view.click(Vector2(10, 10), view.session)
	check(taps.size() == 1 and picks.is_empty(), "tap")
	view.structure_adding = false
	view.click(Vector2(10, 10), view.session)
	check(picks.size() == 1, "pick")


func test_press_drag_and_release_move_a_structure() -> void:
	var view := _view()
	var picked: Array = []
	var moved: Array = []
	view.structure_picked.connect(func(id: String) -> void: picked.append(id))
	view.structure_moved.connect(func(_id: String, at: Vector2) -> void: moved.append(at))
	var at := _pixel(view)
	check(view._handle_structure_drag(_left(true, at)), "press not claimed")
	var motion := InputEventMouseMotion.new()
	motion.position = at + Vector2(20, 0)
	view._gui_input(motion)
	check(picked.size() == 1 and moved.size() == 1, "drag not reported")
	check(view._handle_structure_drag(_left(false, at)), "release not claimed")
	check(not view._handle_structure_drag(_left(false, at)), "second release claimed")
	check(not view._handle_structure_drag(_left(true, Vector2(-500, -500))), "empty press claimed")
	check(not view._handle_structure_drag(motion), "motion without a drag claimed")


func test_drawing_covers_selected_unselected_and_hidden_layers() -> void:
	var view := _view()
	view.structure_selected = view._structures[0]["id"]
	view.queue_redraw()
	await view.get_tree().process_frame
	view.structure_selected = ""
	view.queue_redraw()
	await view.get_tree().process_frame
	# A footprint without four corners is skipped, and a switched-off layer draws nothing.
	view._draw_structure({"id": "x", "corners": PackedVector2Array()})
	view.layers = MapLayers.new()
	view.structure_editing = false
	view.layers.set_on(MapLayers.STRUCTURES, false)
	view.queue_redraw()
	await view.get_tree().process_frame
	check(true, "drawing raised no error")

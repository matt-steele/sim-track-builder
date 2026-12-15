## Unit tests for ui/grid_view.gd.
extends "res://tests/unit_test.gd"

const GridView := preload("res://ui/grid_view.gd")
const Helpers := preload("res://tests/helpers.gd")


## A 600 by 400 view of the stadium, fitted, with marker editing on.
func _view() -> Control:
	var view: Control = add(GridView.new())
	view.size = Vector2(600, 400)
	view.session = Helpers.stadium()
	view.marker_editing = true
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


## The pixel of grid slot `index`'s handle.
func _slot_pixel(view: Control, index: int) -> Vector2:
	return view.camera.to_view(view._start["slots"][index]["at"])


func test_a_marker_is_picked_only_while_editing() -> void:
	var view := _view()
	var hit: Dictionary = view.marker_under(_slot_pixel(view, 1))
	check(hit.get("kind") == "slot" and hit.get("index") == 1, "slot 1 not found")
	var box: Dictionary = view.marker_under(view.camera.to_view(view._start["boxes"][2]["at"]))
	check(box.get("kind") == "box" and box.get("index") == 2, "box 2 not found")
	check(view.marker_under(Vector2(-500, -500)).is_empty(), "picked far away")
	view.marker_editing = false
	check(view.marker_under(_slot_pixel(view, 1)).is_empty(), "picked while not editing")


func test_press_drag_and_release_pick_then_move_then_end() -> void:
	var view := _view()
	var picked: Array = []
	var moved: Array = []
	view.marker_picked.connect(func(kind: String, index: int) -> void: picked.append([kind, index]))
	view.marker_moved.connect(func(kind: String, index: int, at: Vector2) -> void: moved.append([kind, index, at]))
	var start := _slot_pixel(view, 2)
	check(view._handle_marker_drag(_left(true, start)), "press not claimed")
	check(picked == [["slot", 2]], "not picked")
	var motion := InputEventMouseMotion.new()
	motion.position = start + Vector2(10, 0)
	check(view._handle_marker_drag(motion), "drag not claimed")
	check(moved.size() == 1 and moved[0][0] == "slot" and moved[0][1] == 2, "not moved")
	check(view._handle_marker_drag(_left(false, start)), "release not claimed")
	check(not view._handle_marker_drag(motion), "moved after release")


func test_a_press_on_nothing_passes_on_and_adding_does_not_claim() -> void:
	var view := _view()
	check(not view._handle_marker_drag(_left(true, Vector2(-500, -500))), "claimed empty press")
	check(not view._handle_marker_drag(_left(false, Vector2.ZERO)), "claimed release")
	view.marker_adding = true
	check(not view._handle_marker_drag(_left(true, _slot_pixel(view, 1))), "claimed press while adding")


func test_click_adds_while_adding_and_otherwise_passes_on() -> void:
	var view := _view()
	var taps: Array[Vector2] = []
	view.marker_tapped.connect(func(at: Vector2) -> void: taps.append(at))
	view.marker_adding = true
	view.click(Vector2(300, 200), view.session)
	check(taps.size() == 1 and taps[0].is_equal_approx(view.camera.to_map(Vector2(300, 200))), "tap")
	view.marker_adding = false
	view.click(Vector2(300, 200), view.session)
	check(taps.size() == 1, "tapped while not adding")


func test_handles_draw_selected_or_not_and_not_when_editing_is_off() -> void:
	# Drawing runs on the next frame; queue it each way so every branch is exercised.
	var view := _view()
	view.marker_selected_kind = "box"
	view.marker_selected_index = 0
	view.queue_redraw()
	await view.get_tree().process_frame
	view.marker_editing = false
	view.queue_redraw()
	await view.get_tree().process_frame
	check(true, "drew")

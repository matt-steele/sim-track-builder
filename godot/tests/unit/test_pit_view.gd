## Unit tests for ui/pit_view.gd.
extends "res://tests/unit_test.gd"

const PitView := preload("res://ui/pit_view.gd")
const Helpers := preload("res://tests/helpers.gd")


## A 600 by 400 view showing the stadium with a pit lane beside its first straight, fitted, with pit editing on.
func _view() -> Control:
	var view: Control = add(PitView.new())
	view.size = Vector2(600, 400)
	view.session = Helpers.stadium()
	view.session.add_pit_lane(0)
	view.show_session(view.session)
	view.camera.fit(view._left + view._right, view.size, view.MARGIN_PX)
	view._fit_pending = false
	view.pit_editing = true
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


## The view's handle with id `id`.
func _handle(view: Control, id: String) -> Dictionary:
	for handle: Dictionary in view._pit_handles:
		if handle["id"] == id:
			return handle
	return {}


func test_show_session_takes_the_lane_and_its_handles() -> void:
	var view := _view()
	check(view.has_pit_shape(), "no lane")
	check(view._pit["centre"].size() > 10 and view._pit["boxes"].size() > 0, "lane or boxes")
	check(not _handle(view, "entry").is_empty() and not _handle(view, "exit").is_empty(), "merges")
	check(not _handle(view, "body").is_empty(), "body")
	view.session.remove_pit_lane()
	view.show_session(view.session)
	check(not view.has_pit_shape() and view._pit_handles.is_empty(), "lane kept")


func test_pit_handle_under() -> void:
	var view := _view()
	var entry: Vector2 = view.camera.to_view(_handle(view, "entry")["at"])
	check(view.pit_handle_under(entry) == "entry", "entry under")
	check(view.pit_handle_under(Vector2(-500, -500)) == "", "handle far away")
	view.pit_editing = false
	check(view.pit_handle_under(entry) == "", "picked while not editing")
	view.pit_editing = true
	view.session = null
	check(view.pit_handle_under(entry) == "", "picked without a session")


func test_click_taps_while_adding_and_picks_otherwise() -> void:
	var view := _view()
	var taps: Array = []
	var picks: Array = []
	view.pit_tapped.connect(func(at: Vector2) -> void: taps.append(at))
	view.element_picked.connect(func(index: int) -> void: picks.append(index))
	view.pit_adding = true
	view.click(Vector2(10, 10), view.session)
	check(taps.size() == 1 and taps[0].is_equal_approx(view.camera.to_map(Vector2(10, 10))), "tap")
	view.pit_adding = false
	view.click(Vector2(10, 10), view.session)
	check(picks.size() == 1 and taps.size() == 1, "pick")


func test_pressing_a_handle_claims_the_drag() -> void:
	var view := _view()
	var picked: Array = []
	var moved: Array = []
	view.pit_handle_picked.connect(func(id: String) -> void: picked.append(id))
	view.pit_handle_moved.connect(func(id: String, at: Vector2) -> void: moved.append([id, at]))
	var at: Vector2 = view.camera.to_view(_handle(view, "exit")["at"])
	var offset_before: Vector2 = view.camera.offset
	view._gui_input(_left(true, at))
	view._gui_input(_motion(at + Vector2(5, 0)))
	view._gui_input(_left(false, at + Vector2(5, 0)))
	check(picked == ["exit"], "picked")
	check(moved.size() == 1 and moved[0][0] == "exit", "moved")
	check(view.camera.offset == offset_before and view._pit_drag_id == "", "panned or still dragging")


func test_a_drag_off_the_handles_still_pans() -> void:
	var view := _view()
	var offset_before: Vector2 = view.camera.offset
	view._gui_input(_left(true, Vector2(-500, -500)))
	check(view._pit_drag_id == "", "claimed a drag off the handles")
	view._gui_input(_motion(Vector2(-480, -500)))
	view._gui_input(_left(false, Vector2(-480, -500)))
	check(view.camera.offset != offset_before, "did not pan")


func test_handle_colour_and_radius() -> void:
	var entry := {"id": "entry", "kind": "merge"}
	var blend := {"id": "entry/n1", "kind": "blend"}
	check(PitView.handle_colour(entry) == PitView.PIT_HANDLE_COLOURS["entry"], "entry colour")
	check(PitView.handle_colour({"id": "exit", "kind": "merge"}) == PitView.PIT_HANDLE_COLOURS["exit"], "exit colour")
	check(PitView.handle_colour(blend) == PitView.PIT_HANDLE_COLOURS["blend"], "blend colour")
	check(PitView.handle_colour({"id": "entry_area", "kind": "area"}) == PitView.PIT_HANDLE_COLOURS["area"], "area colour")
	check(PitView.handle_colour({"id": "x", "kind": "other"}) == PitView.PIT_HANDLE_COLOURS["blend"], "fallback")
	check(PitView.handle_radius(blend) == PitView.PIT_BLEND_RADIUS_PX, "blend radius")
	check(PitView.handle_radius(entry) == PitView.PIT_HANDLE_RADIUS_PX, "merge radius")


func test_draw_overlays_runs_with_and_without_editing_and_a_crossing() -> void:
	var view := _view()
	view.pit_selected = "entry"
	view.queue_redraw()
	await view.get_tree().process_frame
	view.pit_editing = false
	# A merge on the far side crosses the track, which draws the lane's edges as a warning.
	view.session.set_pit_setting("/exit/at/side", "left" if view.session.pit_settings("exit")[0]["value"] == "right" else "right")
	view.show_session(view.session)
	check(not view._pit["can_export"], "crossing lane can export")
	view.queue_redraw()
	await view.get_tree().process_frame
	view._pit = {"centre": PackedVector2Array(), "left": PackedVector2Array(), "right": PackedVector2Array()}
	view.queue_redraw()
	await view.get_tree().process_frame
	check(view.has_pit_shape(), "shape gone")

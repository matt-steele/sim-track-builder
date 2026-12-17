## Unit tests for ui/track_view.gd.
extends "res://tests/unit_test.gd"

const TrackView := preload("res://ui/track_view.gd")
const Helpers := preload("res://tests/helpers.gd")


## A 600 by 400 view showing a new session's layout, fitted.
func _view() -> Control:
	var view: Control = add(TrackView.new())
	view.size = Vector2(600, 400)
	view.session = TrackSession.new()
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


## A mouse motion event.
func _motion(at: Vector2, relative: Vector2) -> InputEventMouseMotion:
	var e := InputEventMouseMotion.new()
	e.position = at
	e.relative = relative
	return e


func test_show_session_takes_edges_selection_and_ends() -> void:
	var view := _view()
	check(view._left.size() > 10 and view._centre.size() == view._left.size(), "edges")
	check(view._sel_left.is_empty() and view._ends.size() == 2, "selection or ends")
	view.session.select(1)
	view.show_session(view.session)
	check(view._sel_left.size() > 2, "selection not shown")


func test_redrawing_never_changes_the_track_points() -> void:
	# Regression: drawing used to convert the stored points in place, so a pan made the track vanish.
	var view := _view()
	var before: PackedVector2Array = view._left.duplicate()
	view.pan(Vector2(40, 30))
	await tree.process_frame
	view.pan(Vector2(5, 5))
	await tree.process_frame
	check(view._left == before, "track points changed by drawing")


func test_center_on_puts_the_point_mid_view_and_cancels_a_pending_fit() -> void:
	var view := _view()
	view.fit()
	view.center_on(Vector2(40, 25))
	check(not view._fit_pending, "fit still pending")
	var px: Vector2 = view.camera.to_view(Vector2(40, 25))
	check_near(px.x, 300.0, "x")
	check_near(px.y, 200.0, "y")


func test_fit_and_reset_rotation() -> void:
	var view := _view()
	view.fit()
	check(view._fit_pending, "fit not pending")
	view.rotate_at(Vector2(10, 10), 1.0)
	view.reset_rotation()
	check_near(view.camera.angle, 0.0, "north not up")


func test_add_buttons_follow_the_camera_and_are_found() -> void:
	var view := _view()
	view.rotate_at(view.size / 2.0, 0.7)
	var start: Vector2 = view._add_button_at(view._ends[0])
	check(start.distance_to(view.camera.to_view(view._ends[0]["at"])) > view.ADD_GAP_PX, "too close")
	check(view._end_under(start) == 0, "start button not found")
	check(view._end_under(view._add_button_at(view._ends[1])) == 1, "finish button not found")
	check(view._end_under(Vector2(-100, -100)) == -1, "found a button off the view")


func test_click_presses_buttons_or_picks() -> void:
	var view := _view()
	var seen := []
	view.end_pressed.connect(func(at_start: bool) -> void: seen.append(at_start))
	view.element_picked.connect(func(i: int) -> void: seen.append(i))
	view.click(view._add_button_at(view._ends[1]), view.session)
	view.click(view.camera.to_view(Vector2(10, 0)), view.session)
	view.click(Vector2(1, 1), view.session)
	check(seen == [false, 0, -1], "got %s" % [seen])


func test_gui_input_routes_each_event_kind() -> void:
	var view := _view()
	var scale: float = view.camera.scale
	var pinch := InputEventMagnifyGesture.new()
	pinch.factor = 2.0
	view._gui_input(pinch)
	check_near(view.camera.scale, scale * 2.0, "pinch did not zoom")
	var scroll := InputEventPanGesture.new()
	scroll.delta = Vector2(1, 0)
	var offset: Vector2 = view.camera.offset
	view._gui_input(scroll)
	check(view.camera.offset != offset, "scroll did not pan")


func test_on_button_clicks_on_release_but_not_after_a_drag() -> void:
	var view := _view()
	var picks := []
	view.element_picked.connect(func(i: int) -> void: picks.append(i))
	var road: Vector2 = view.camera.to_view(Vector2(10, 0))
	view._on_button(_button(MOUSE_BUTTON_LEFT, true, road))
	check(picks.is_empty(), "picked on press")
	view._on_button(_button(MOUSE_BUTTON_LEFT, false, road))
	check(picks == [0], "not picked on release")
	view._on_button(_button(MOUSE_BUTTON_LEFT, true, road))
	view._on_motion(_motion(road + Vector2(20, 0), Vector2(20, 0)))
	view._on_button(_button(MOUSE_BUTTON_LEFT, false, road + Vector2(20, 0)))
	check(picks == [0], "a drag clicked")


func test_on_button_wheel_zooms_and_shift_wheel_turns() -> void:
	var view := _view()
	var scale: float = view.camera.scale
	view._on_button(_button(MOUSE_BUTTON_WHEEL_UP, true, Vector2(100, 100)))
	check(view.camera.scale > scale, "no zoom in")
	view._on_button(_button(MOUSE_BUTTON_WHEEL_DOWN, true, Vector2(100, 100)))
	check_near(view.camera.scale, scale, "no zoom out")
	view._on_button(_button(MOUSE_BUTTON_WHEEL_DOWN, false, Vector2(100, 100)))
	check_near(view.camera.scale, scale, "release zoomed")
	var turn := _button(MOUSE_BUTTON_WHEEL_UP, true, Vector2(100, 100))
	turn.shift_pressed = true
	view._on_button(turn)
	check_near(view.camera.angle, view.ROTATE_STEP, "no turn")


func test_on_motion_pans_with_any_button_and_turns_with_alt() -> void:
	var view := _view()
	var offset: Vector2 = view.camera.offset
	view._on_motion(_motion(Vector2(50, 50), Vector2(5, 0)))
	check(view.camera.offset == offset, "panned with no button held")
	for index in [MOUSE_BUTTON_MIDDLE, MOUSE_BUTTON_RIGHT]:
		view._on_button(_button(index, true, Vector2(50, 50)))
		view._on_motion(_motion(Vector2(55, 50), Vector2(5, 0)))
		view._on_button(_button(index, false, Vector2(55, 50)))
	check(view.camera.offset == offset + Vector2(10, 0), "middle or right drag did not pan")
	view._on_button(_button(MOUSE_BUTTON_LEFT, true, Vector2(500, 200)))
	var turn := _motion(Vector2(500, 300), Vector2(0, 100))
	turn.alt_pressed = true
	view._on_motion(turn)
	check(absf(view.camera.angle) > 0.1, "alt drag did not turn")


func test_on_scroll_pans_turns_or_zooms() -> void:
	var view := _view()
	var scroll := InputEventPanGesture.new()
	scroll.delta = Vector2(0, 1)
	var offset: Vector2 = view.camera.offset
	view._on_scroll(scroll)
	check(view.camera.offset == offset - Vector2(0, view.PAN_GESTURE_PX), "no pan")
	scroll.shift_pressed = true
	view._on_scroll(scroll)
	check(absf(view.camera.angle) > 0.0, "no turn")
	scroll.shift_pressed = false
	scroll.meta_pressed = true
	var scale: float = view.camera.scale
	view._on_scroll(scroll)
	check(view.camera.scale < scale, "no zoom")


func test_keys_turn_fit_and_reset() -> void:
	var view := _view()
	check(view.handle_key(KEY_E) and view.camera.angle > 0.0, "E")
	check(view.handle_key(KEY_Q) and absf(view.camera.angle) < 1e-6, "Q")
	view.handle_key(KEY_E)
	check(view.handle_key(KEY_R) and absf(view.camera.angle) < 1e-6, "R")
	check(view.handle_key(KEY_F) and view._fit_pending, "F")
	check(not view.handle_key(KEY_A), "other key handled")
	var key := InputEventKey.new()
	key.pressed = true
	key.keycode = KEY_E
	view._unhandled_key_input(key)
	check(view.camera.angle > 0.0, "unhandled key ignored")
	key.ctrl_pressed = true
	var angle: float = view.camera.angle
	view._unhandled_key_input(key)
	check(view.camera.angle == angle, "ctrl key turned the view")


func test_zoom_rotate_and_pan_forward_to_the_camera() -> void:
	var view := _view()
	var scale: float = view.camera.scale
	view.zoom_at(Vector2(10, 10), 2.0)
	view.rotate_at(Vector2(10, 10), 0.2)
	var offset: Vector2 = view.camera.offset
	view.pan(Vector2(3, 4))
	check_near(view.camera.scale, scale * 2.0, "zoom")
	check_near(view.camera.angle, 0.2, "rotate")
	check(view.camera.offset == offset + Vector2(3, 4), "pan")


func test_drawing_runs_for_empty_open_and_closed_layouts() -> void:
	var view := _view()
	var draws := [0]
	view.draw.connect(func() -> void: draws[0] += 1)
	view.queue_redraw()
	await tree.process_frame
	view.session = Helpers.stadium()
	view.session.select(0)
	view.show_session(view.session)
	view.fit()
	await tree.process_frame
	view._left = PackedVector2Array()
	view.queue_redraw()
	await tree.process_frame
	view._draw_underlays()
	view._draw_overlays()
	check(draws[0] >= 3, "drew %d times" % draws[0])


func test_restore_camera_keeps_the_saved_view_instead_of_fitting() -> void:
	var view := _view()
	view._fit_pending = true
	check(view.restore_camera({"scale": 4.0, "offset": Vector2(1, 2), "angle": 0.0}), "rejected")
	check(not view._fit_pending and view.camera.scale == 4.0, "fit still pending")
	check(not view.restore_camera("junk"), "junk accepted")


func test_the_plain_view_draws_the_layout_start_itself() -> void:
	check(not _view()._draws_start(), "plain view leaves the start line to a layer")


func test_the_view_follows_a_selected_element_that_runs_off_screen() -> void:
	var view := _view()
	# Selecting an element that is fully on screen leaves the view alone.
	view.session.select(1)
	view.show_session(view.session)
	check(not view.selection_off_screen() and not view.follow_selection(), "refit with the element in view")
	# Zoomed in far past the element, it is off screen, so the view refits.
	view.camera.zoom_at(Vector2.ZERO, 50.0)
	check(view.selection_off_screen(), "element not off screen")
	check(view.follow_selection() and view._fit_pending, "view did not refit")


func test_nothing_selected_or_no_size_never_follows() -> void:
	var view := _view()
	check(not view.selection_off_screen() and not view.follow_selection(), "followed with no selection")
	view.session.select(1)
	view.show_session(view.session)
	view.size = Vector2.ZERO
	check(not view.selection_off_screen(), "off screen with no size")

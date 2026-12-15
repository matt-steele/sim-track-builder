## Unit tests for ui/profile_view.gd.
extends "res://tests/unit_test.gd"

const ProfileView := preload("res://ui/profile_view.gd")
const Helpers := preload("res://tests/helpers.gd")


## A 600 by 400 view of the stadium with one slice, fitted, with slice editing on.
func _view() -> Control:
	var view: Control = add(ProfileView.new())
	view.size = Vector2(600, 400)
	view.session = Helpers.stadium()
	view.session.add_profile_slice_at(view.session.edge(TrackSession.EDGE_CENTRE)[20], 1.0)
	view.profile_editing = true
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


## The pixel at the middle of the view's first slice bar.
func _bar_pixel(view: Control) -> Vector2:
	var slice: Dictionary = view._slices[0]
	return view.camera.to_view((slice["left"] + slice["right"]) / 2.0)


func test_show_session_takes_slices_and_shading_only_while_editing() -> void:
	var view := _view()
	check(view._slices.size() == 1 and not view._fall.is_empty(), "slices or shading")
	view.profile_editing = false
	view.show_session(view.session)
	check(view._fall.is_empty(), "shading while not editing")


func test_slice_under_picks_bars_only_while_editing() -> void:
	var view := _view()
	check(view.slice_under(_bar_pixel(view)) == view._slices[0]["id"], "bar")
	check(view.slice_under(Vector2(-500, -500)) == "", "far away")
	view.profile_editing = false
	check(view.slice_under(_bar_pixel(view)) == "", "picked while not editing")


func test_click_while_editing_taps_with_a_snap_and_picks_otherwise() -> void:
	var view := _view()
	var taps: Array = []
	var picks: Array = []
	view.profile_tapped.connect(func(at: Vector2, grace_m: float) -> void: taps.append([at, grace_m]))
	view.element_picked.connect(func(index: int) -> void: picks.append(index))
	view.click(Vector2(10, 10), view.session)
	check(taps.size() == 1 and picks.is_empty(), "tap")
	check_near(taps[0][1], view.metres(ProfileView.SLICE_SNAP_PX), "snap distance")
	view.profile_editing = false
	view.click(Vector2(10, 10), view.session)
	check(picks.size() == 1 and taps.size() == 1, "pick")


func test_right_click_on_a_bar_asks_to_remove_the_slice() -> void:
	var view := _view()
	var asked: Array = []
	view.profile_slice_delete_requested.connect(func(id: String) -> void: asked.append(id))
	var right := _left(true, _bar_pixel(view))
	right.button_index = MOUSE_BUTTON_RIGHT
	check(view._handle_slice_drag(right) and asked == [view._slices[0]["id"]], "asked")
	right.position = Vector2(-500, -500)
	check(not view._handle_slice_drag(right) and asked.size() == 1, "asked off the bar")


func test_pressing_a_bar_claims_the_drag() -> void:
	var view := _view()
	var picked: Array = []
	var moved: Array = []
	view.profile_slice_picked.connect(func(id: String) -> void: picked.append(id))
	view.profile_slice_moved.connect(func(id: String, at: Vector2) -> void: moved.append([id, at]))
	var at := _bar_pixel(view)
	var offset_before: Vector2 = view.camera.offset
	view._gui_input(_left(true, at))
	var motion := InputEventMouseMotion.new()
	motion.position = at + Vector2(5, 0)
	motion.relative = Vector2(5, 0)
	view._gui_input(motion)
	view._gui_input(_left(false, motion.position))
	check(picked.size() == 1 and moved.size() == 1, "signals")
	check(view.camera.offset == offset_before, "map panned during a bar drag")
	check(not view._handle_slice_drag(motion), "drag after release")


func test_fall_colours_tint_by_direction() -> void:
	check(ProfileView.fall_colour(0.0) == ProfileView.ROAD, "level")
	var right: Color = ProfileView.fall_colour(1.0)
	var left: Color = ProfileView.fall_colour(-1.0)
	check(right.is_equal_approx(ProfileView.ROAD.lerp(ProfileView.FALLS_RIGHT, ProfileView.TINT_STRENGTH)), "right")
	check(left.is_equal_approx(ProfileView.ROAD.lerp(ProfileView.FALLS_LEFT, ProfileView.TINT_STRENGTH)), "left")


func test_draws_selected_and_plain_bars() -> void:
	var view := _view()
	view.profile_selected = view._slices[0]["id"]
	view.queue_redraw()
	await tree.process_frame
	view.profile_selected = ""
	view._fall = {}
	view.queue_redraw()
	await tree.process_frame
	check(true, "drawing failed")

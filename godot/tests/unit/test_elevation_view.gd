## Unit tests for ui/elevation/elevation_view.gd.
extends "res://tests/unit_test.gd"

const ElevationView := preload("res://ui/elevation/elevation_view.gd")
const SideKnobs := preload("res://ui/elevation/side_knobs.gd")
const Helpers := preload("res://tests/helpers.gd")


## A view in the tree, 1000 x 500, showing the stadium with one point at 150 m.
func _view() -> Control:
	var view: Control = add(ElevationView.new())
	view.size = Vector2(1000, 500)
	var s := Helpers.stadium()
	s.add_elevation_at_s(150.0)
	view.show_session(s)
	return view


## A left button event at `pixel`.
func _left(pixel: Vector2, pressed: bool, double := false) -> InputEventMouseButton:
	var e := InputEventMouseButton.new()
	e.button_index = MOUSE_BUTTON_LEFT
	e.pressed = pressed
	e.double_click = double
	e.position = pixel
	return e


## A mouse motion to `pixel`, moved by `relative`.
func _motion(pixel: Vector2, relative := Vector2.ZERO) -> InputEventMouseMotion:
	var e := InputEventMouseMotion.new()
	e.position = pixel
	e.relative = relative
	return e


## The pixel of point 0's handle `part`.
func _handle(view: Control, part: String) -> Vector2:
	for h: Dictionary in SideKnobs.handles(view._data["points"], view.axes):
		if h["part"] == part:
			return h["at"]
	return Vector2.INF


func test_show_session_reads_the_track_and_fits_the_lap() -> void:
	var view := _view()
	check(view._data["section"].size() == ElevationView.SAMPLES, "section")
	check(view._data["spans"].size() == 4 and view._data["labels"][0] == "1 Straight", "spans and labels")
	check(view._data["points"].size() == 1 and view._data["start_s"] >= 0.0, "points and start")
	check_near(view.axes.visible_range().y, view._data["section"][ElevationView.SAMPLES - 1].x, "whole lap", 0.01)


func test_hidden_view_reads_the_track_when_shown() -> void:
	var view: Control = add(ElevationView.new())
	view.visible = false
	view.show_session(Helpers.stadium())
	check(view._dirty and view._data["section"].is_empty(), "read while hidden")
	view.visible = true
	check(not view._dirty and not view._data["section"].is_empty(), "not read when shown")
	view.reload(true)
	view._session = null
	view.reload(true)
	check(view.add_at(10.0) == "" and not view.drag_to(Vector2.ZERO), "worked with no track")


func test_dragging_a_knob_sets_the_height_and_reports_once() -> void:
	var view := _view()
	var edited := [0]
	var picked := [""]
	view.point_edited.connect(func() -> void: edited[0] += 1)
	view.point_picked.connect(func(id: String) -> void: picked[0] = id)
	var knob := _handle(view, SideKnobs.PART_BOTH)
	var up := knob - Vector2(0, view.axes.px_per_m_height() * 2.0)
	check(view.handle_input(_left(knob, true)) and picked[0] != "", "grab")
	var low: float = view.axes.low_m
	check(view.handle_input(_motion(up)), "drag")
	check_near(view.axes.low_m, low, "height axis held while dragging")
	check_near(view._session.elevation_points()[0]["left_m"], 2.0, "raised", 0.1)
	check(edited[0] == 0, "reported mid-drag")
	view.handle_input(_left(up, false))
	check(edited[0] == 1 and view.selected_point == picked[0], "reported once")


func test_dragging_the_arrow_slides_the_point() -> void:
	var view := _view()
	var arrow := _handle(view, SideKnobs.PART_SLIDE)
	view.press(arrow)
	check(view.drag_to(arrow + Vector2(50.0 / view.axes.m_per_px, 0.0)), "slide")
	check_near(view._session.elevation_points()[0]["s"], 200.0, "slid 50 m", 0.6)
	view.release(arrow)
	check(not view.drag_to(arrow), "dragged after release")


func test_a_refused_drag_changes_nothing() -> void:
	# A second point 1 m away cannot be slid onto the first.
	var view := _view()
	view._session.add_elevation_at_s(400.0)
	view.reload(true)
	var second: Dictionary = view._data["points"][1]
	view._grab = {"id": second["id"], "part": SideKnobs.PART_SLIDE, "offset": 0.0}
	check(not view.drag_to(Vector2(view.axes.to_pixel(150.2, 0.0).x, 0)), "crowded slide accepted")


func test_split_point_shows_edge_knobs_that_bank() -> void:
	var view := _view()
	var id: String = view._data["points"][0]["id"]
	view._session.set_elevation_linked(id, false)
	view.reload(true)
	var left := _handle(view, SideKnobs.PART_LEFT)
	view.press(left)
	view.drag_to(left - Vector2(0, view.axes.px_per_m_height()))
	var p: Dictionary = view._session.elevation_points()[0]
	check(p["left_m"] > p["right_m"] + 0.5, "banked")


func test_band_click_picks_the_element() -> void:
	var view := _view()
	var picked := [-1]
	view.element_picked.connect(func(i: int) -> void: picked[0] = i)
	var rect := SideKnobs.band_rect(400.0, 450.0, view.axes)
	view.press(rect.get_center())
	check(picked[0] == 2, "element under 400 m is the far straight, got %d" % picked[0])


func test_clicks_add_points_only_while_adding_or_on_double_click() -> void:
	var view := _view()
	var added := [""]
	view.point_added.connect(func(id: String) -> void: added[0] = id)
	var spot: Vector2 = view.axes.to_pixel(500.0, 0.0)
	view.press(spot)
	view.release(spot)
	check(added[0] == "", "added without adding on")
	view.adding = true
	view.press(spot)
	view.release(spot)
	check(added[0] != "" and view.selected_point == added[0], "add")
	var other: Vector2 = view.axes.to_pixel(700.0, 0.0)
	view.reload(true)
	check(view.handle_input(_left(other, true, true)), "double-click add")
	var points: Array = view._session.elevation_points()
	check(points.size() == 3, "three points")
	check_near(points[points.size() - 1]["s"], 700.0, "where clicked", 1.0)
	view.handle_input(_left(_handle(view, SideKnobs.PART_BOTH), true, true))
	check(view._session.elevation_points().size() == 3, "double-click on a knob added")


func test_zoom_pan_and_fit() -> void:
	var view := _view()
	var wheel := InputEventMouseButton.new()
	wheel.button_index = MOUSE_BUTTON_WHEEL_UP
	wheel.pressed = true
	wheel.position = Vector2(500, 200)
	var whole: float = view.axes.m_per_px
	check(view.handle_input(wheel) and view.axes.m_per_px < whole and not view._fitted, "zoom in")
	wheel.button_index = MOUSE_BUTTON_WHEEL_DOWN
	view.handle_input(wheel)
	wheel.button_index = MOUSE_BUTTON_RIGHT
	check(not view.handle_input(wheel), "right button used")
	view.zoom_at(500.0, 4.0)
	var empty := Vector2(500, 30)
	view.press(empty)
	var before: float = view.axes.start_m
	check(view.handle_input(_motion(empty - Vector2(40, 0), Vector2(-40, 0))), "pan drag")
	check(view.axes.start_m > before, "panned")
	view.release(empty)
	check(not view.handle_input(_motion(empty)), "motion with nothing held used")
	var gesture := InputEventPanGesture.new()
	gesture.delta = Vector2(-2, 0)
	check(view.handle_input(gesture), "scroll")
	var pinch := InputEventMagnifyGesture.new()
	pinch.factor = 1.5
	pinch.position = Vector2(500, 200)
	check(view.handle_input(pinch), "pinch")
	var key := InputEventKey.new()
	key.pressed = true
	key.keycode = KEY_F
	check(view.handle_input(key) and view._fitted and is_zero_approx(view.axes.start_m), "fit")
	key.keycode = KEY_G
	check(not view.handle_input(key), "other key used")


func test_resize_keeps_a_fitted_lap_fitted() -> void:
	var view := _view()
	view.size = Vector2(600, 500)
	check_near(view.axes.visible_range().y, view.axes.length_m, "still whole", 0.01)
	view.queue_redraw()
	await tree.process_frame

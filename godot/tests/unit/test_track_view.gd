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
	view._apply_fit()
	return view


func test_show_session_takes_edges_selection_and_ends() -> void:
	var view := _view()
	check(view._left.size() > 10 and view._centre.size() == view._left.size(), "edges")
	check(view._sel_left.is_empty() and view._ends.size() == 2, "selection or ends")
	view.session.select(1)
	view.show_session(view.session)
	check(view._sel_left.size() > 2, "selection not shown")


func test_fit_marks_pending() -> void:
	var view := _view()
	view.fit()
	check(view._fit_pending, "fit not pending")


func test_apply_fit_keeps_the_layout_inside_the_margin() -> void:
	var view := _view()
	for p: Vector2 in view._left + view._right:
		var px: Vector2 = view.to_view(p)
		check(px.x >= view.MARGIN_PX - 0.5 and px.x <= 600.0 - view.MARGIN_PX + 0.5, "x out: %s" % px)
		check(px.y >= view.MARGIN_PX - 0.5 and px.y <= 400.0 - view.MARGIN_PX + 0.5, "y out: %s" % px)


func test_to_map_and_to_view_are_inverses() -> void:
	var view := _view()
	var p := Vector2(12.5, -3.0)
	var back: Vector2 = view.to_map(view.to_view(p))
	check_near(back.x, p.x, "x")
	check_near(back.y, p.y, "y")


func test_add_buttons_sit_beyond_the_ends_and_are_found() -> void:
	var view := _view()
	var start: Vector2 = view._add_button_at(view._ends[0])
	check(start.distance_to(view.to_view(view._ends[0]["at"])) > view.ADD_GAP_PX, "too close")
	check(view._end_under(start) == 0, "start button not found")
	check(view._end_under(view._add_button_at(view._ends[1])) == 1, "finish button not found")
	check(view._end_under(Vector2(-100, -100)) == -1, "found a button off the view")


func test_click_presses_buttons_or_picks() -> void:
	var view := _view()
	var seen := []
	view.end_pressed.connect(func(at_start: bool) -> void: seen.append(at_start))
	view.element_picked.connect(func(i: int) -> void: seen.append(i))
	view.click(view._add_button_at(view._ends[1]), view.session)
	view.click(view.to_view(Vector2(10, 0)), view.session)
	view.click(Vector2(1, 1), view.session)
	check(seen == [false, 0, -1], "got %s" % [seen])


func test_gui_input_clicks_zooms_and_pans() -> void:
	var view := _view()
	var picks := []
	view.element_picked.connect(func(i: int) -> void: picks.append(i))
	var press := InputEventMouseButton.new()
	press.pressed = true
	press.button_index = MOUSE_BUTTON_LEFT
	press.position = view.to_view(Vector2(10, 0))
	view._gui_input(press)
	check(picks == [0], "click not picked")
	var scale: float = view._scale
	press.button_index = MOUSE_BUTTON_WHEEL_UP
	view._gui_input(press)
	check(view._scale > scale, "no zoom in")
	press.button_index = MOUSE_BUTTON_WHEEL_DOWN
	view._gui_input(press)
	check_near(view._scale, scale, "no zoom out")
	press.button_index = MOUSE_BUTTON_RIGHT
	view._gui_input(press)
	var motion := InputEventMouseMotion.new()
	motion.relative = Vector2(5, 7)
	var offset: Vector2 = view._offset
	view._gui_input(motion)
	check(view._offset == offset + Vector2(5, 7), "no pan")


func test_zoom_at_keeps_the_point_under_the_mouse() -> void:
	var view := _view()
	var pixel := Vector2(200, 150)
	var before: Vector2 = view.to_map(pixel)
	view.zoom_at(pixel, 2.0)
	var after: Vector2 = view.to_map(pixel)
	check_near(before.x, after.x, "x moved")
	check_near(before.y, after.y, "y moved")


func test_pan_moves_the_offset() -> void:
	var view := _view()
	var offset: Vector2 = view._offset
	view.pan(Vector2(3, 4))
	check(view._offset == offset + Vector2(3, 4), "not moved")


func test_thin_keeps_every_nth_and_the_last() -> void:
	var pts := PackedVector2Array([Vector2(0, 0), Vector2(1, 0), Vector2(2, 0), Vector2(3, 0), Vector2(4, 0), Vector2(5, 0)])
	check(TrackView.thin(pts, 1) == pts, "stride 1 changed the points")
	check(TrackView.thin(pts, 2) == PackedVector2Array([Vector2(0, 0), Vector2(2, 0), Vector2(4, 0), Vector2(5, 0)]), "stride 2")
	check(TrackView.thin(pts, 5) == PackedVector2Array([Vector2(0, 0), Vector2(5, 0)]), "stride 5")


func test_to_view_thin_bounds_the_segment_count() -> void:
	var view := _view()
	var many := PackedVector2Array()
	for i in view.MAX_DRAW_SEGMENTS * 3:
		many.append(Vector2(i, 0))
	check(view._to_view_thin(many).size() <= view.MAX_DRAW_SEGMENTS + 2, "not thinned")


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
	check(draws[0] >= 3, "drew %d times" % draws[0])
	# The pieces draw on their own too.
	view._fill_band(PackedVector2Array(), PackedVector2Array(), Color.RED)

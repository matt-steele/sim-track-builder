## Unit tests for ui/runoff_view.gd.
extends "res://tests/unit_test.gd"

const RunoffView := preload("res://ui/runoff_view.gd")
const MapLayers := preload("res://ui/map_layers.gd")
const Helpers := preload("res://tests/helpers.gd")


## A 600 by 400 view showing the stadium with gravel trap `a1`, fitted, with area editing on.
func _view() -> Control:
	var view: Control = add(RunoffView.new())
	view.size = Vector2(600, 400)
	view.session = Helpers.stadium()
	Helpers.add_area(view.session)
	view.show_session(view.session)
	view.camera.fit(view._left + view._right, view.size, view.MARGIN_PX)
	view._fit_pending = false
	view.runoff_editing = true
	view.runoff_area = "a1"
	return view


## A left button event.
func _left(pressed: bool, at: Vector2) -> InputEventMouseButton:
	var e := InputEventMouseButton.new()
	e.button_index = MOUSE_BUTTON_LEFT
	e.pressed = pressed
	e.position = at
	return e


## The pixel of handle `id` in `view`.
func _handle_pixel(view: Control, id: String) -> Vector2:
	for handle: Dictionary in view._runoff_handles:
		if handle["id"] == id:
			return view.camera.to_view(handle["at"])
	return Vector2(-1000, -1000)


## The pixel at the middle of area `a1`'s fill: halfway between the edge and its boundary.
func _inside_pixel(view: Control) -> Vector2:
	return view.camera.to_view(Helpers.beside_left(view.session, 150.0, 8.0))


func test_show_session_takes_the_areas_and_handles() -> void:
	var view := _view()
	check(view._areas.size() == 1 and view._areas[0]["ring"].size() > 10, "area")
	check(view._runoff_handles.size() == 4, "handles")
	view.session.remove_runoff_area("a1")
	view.show_session(view.session)
	check(view._areas.is_empty() and view._runoff_handles.is_empty(), "kept")


func test_runoff_handle_under_and_area_under() -> void:
	var view := _view()
	var point := _handle_pixel(view, "a1/0")
	check(view.runoff_handle_under(point) == "a1/0", "point under")
	check(view.runoff_handle_under(Vector2(-500, -500)) == "", "far away")
	check(view.runoff_area_under(_inside_pixel(view)) == "a1", "area under")
	check(view.runoff_area_under(Vector2(-500, -500)) == "", "no area far away")
	view.runoff_editing = false
	check(view.runoff_handle_under(point) == "", "picked while not editing")
	view.runoff_editing = true
	view.session = null
	check(view.runoff_handle_under(point) == "", "picked without a session")


func test_click_taps_picks_areas_or_elements() -> void:
	var view := _view()
	var taps: Array = []
	var areas: Array = []
	var picks: Array = []
	view.runoff_tapped.connect(func(at: Vector2) -> void: taps.append(at))
	view.runoff_area_picked.connect(func(id: String) -> void: areas.append(id))
	view.element_picked.connect(func(i: int) -> void: picks.append(i))
	view.runoff_adding = true
	view.click(Vector2(10, 10), view.session)
	check(taps.size() == 1, "tap while adding")
	view.runoff_adding = false
	view.click(_inside_pixel(view), view.session)
	check(areas == ["a1"], "area pick")
	view.click(Vector2(10, 10), view.session)
	check(picks.size() == 1, "element pick elsewhere")
	view.runoff_editing = false
	view.click(_inside_pixel(view), view.session)
	check(areas.size() == 1 and picks.size() == 2, "areas only pick while editing")


func test_a_press_on_a_handle_claims_the_drag() -> void:
	var view := _view()
	var picked: Array = []
	var moved: Array = []
	view.runoff_handle_picked.connect(func(id: String) -> void: picked.append(id))
	view.runoff_handle_moved.connect(func(id: String, at: Vector2) -> void: moved.append([id, at]))
	var start := _handle_pixel(view, "a1/0")
	check(view._handle_runoff_drag(_left(true, start)), "press not claimed")
	var motion := InputEventMouseMotion.new()
	motion.position = start + Vector2(0, -10)
	view._gui_input(motion)
	check(picked == ["a1/0"] and moved.size() == 1 and moved[0][0] == "a1/0", "drag not reported")
	check(view._handle_runoff_drag(_left(false, start)), "release not claimed")
	check(not view._handle_runoff_drag(_left(true, Vector2(-500, -500))), "empty press claimed")
	check(not view._handle_runoff_drag(_left(false, Vector2(-500, -500))), "release after nothing")
	check(not view._handle_runoff_drag(motion), "motion without a drag")


func test_static_helpers() -> void:
	check(is_equal_approx(RunoffView.surface_colour("gravel").a, RunoffView.AREA_FILL_ALPHA), "alpha")
	check(RunoffView.surface_colour("lava") == RunoffView.surface_colour("grass"), "fallback")
	check(RunoffView.area_of("a12/3") == "a12", "area of")
	check(RunoffView.height_label(0.0) == "" and RunoffView.height_label(1.25) == "+1.3 m", "label")
	check(RunoffView.height_label(-2.0) == "-2.0 m", "negative label")
	check(RunoffView.height_label(-1.25) == "-1.2 m", "halves round up")


func test_drawing_runs_with_and_without_editing() -> void:
	var view := _view()
	var draws := [0]
	view.draw.connect(func() -> void: draws[0] += 1)
	view.runoff_area = "a1"
	view.runoff_selected = "a1/start"
	view.session.set_runoff_point_field("a1/0", "heightOffsetM", 1.5)
	view.show_session(view.session)
	await tree.process_frame
	# A broken area draws its knot line; a degenerate ring is skipped.
	view._areas[0]["outer"] = PackedVector2Array()
	view._fill_area(PackedVector2Array([Vector2.ZERO, Vector2.ZERO, Vector2.ZERO]), Color.WHITE)
	view._fill_area(PackedVector2Array(), Color.WHITE)
	view.queue_redraw()
	await tree.process_frame
	view.runoff_editing = false
	view.queue_redraw()
	await tree.process_frame
	view._draw_underlays()
	view._draw_overlays()
	check(draws[0] >= 3, "drew %d times" % draws[0])


func test_only_the_selected_areas_handles_are_shown_and_picked() -> void:
	var view := _view()
	var point := _handle_pixel(view, "a1/0")
	check(view.handle_shown("a1/0") and not view.handle_shown("a2/0") and not view.handle_shown(""), "shown")
	view.runoff_area = ""
	check(not view.handle_shown("a1/0"), "shown with no area selected")
	check(view.runoff_handle_under(point) == "", "picked a hidden area's handle")
	view.runoff_area = "a1"
	check(view.runoff_handle_under(point) == "a1/0", "selected area's handle not picked")


func test_areas_layer_hides_the_fill_unless_editing() -> void:
	var view := _view()
	view.layers = MapLayers.new()
	view.layers.set_on(MapLayers.AREAS, false)
	check(view.layer_drawn(MapLayers.AREAS, view.runoff_editing), "hidden while its tool is open")
	view.runoff_editing = false
	check(not view.layer_drawn(MapLayers.AREAS, view.runoff_editing), "drawn while off")
	view.queue_redraw()


func test_the_curve_being_drawn_is_drawn_while_editing() -> void:
	var view := _view()
	var draws := [0]
	view.draw.connect(func() -> void: draws[0] += 1)
	view.runoff_curve = PackedVector2Array([Vector2(0, 0), Vector2(20, 5), Vector2(40, 0)])
	view.queue_redraw()
	await tree.process_frame
	view.runoff_curve = PackedVector2Array([Vector2(0, 0)])
	view.queue_redraw()
	await tree.process_frame
	view.runoff_curve = PackedVector2Array()
	view.queue_redraw()
	await tree.process_frame
	check(draws[0] >= 3, "drew %d times" % draws[0])

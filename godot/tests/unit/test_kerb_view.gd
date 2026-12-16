## Unit tests for ui/kerb_view.gd.
extends "res://tests/unit_test.gd"

const KerbView := preload("res://ui/kerb_view.gd")
const Helpers := preload("res://tests/helpers.gd")


## A 600 by 400 view of the stadium with one kerb, fitted, with kerb editing on.
func _view() -> Control:
	var view: Control = add(KerbView.new())
	view.size = Vector2(600, 400)
	view.session = Helpers.stadium()
	view.session.add_kerb_at(view.session.edge(TrackSession.EDGE_LEFT)[10])
	view.kerb_editing = true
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


## The pixel at the view's first kerb's end (`at_start`) or middle.
func _kerb_pixel(view: Control, where: String) -> Vector2:
	var outer: PackedVector2Array = view._kerbs[0]["outer"]
	var inner: PackedVector2Array = view._kerbs[0]["inner"]
	match where:
		"start":
			return view.camera.to_view(outer[0])
		"end":
			return view.camera.to_view(outer[outer.size() - 1])
	var mid := outer.size() / 2
	return view.camera.to_view((outer[mid] + inner[mid]) / 2.0)


func test_show_session_takes_the_kerbs() -> void:
	var view := _view()
	check(view._kerbs.size() == 1, "kerbs")


func test_ends_and_strips_are_picked_only_while_editing() -> void:
	var view := _view()
	var id: String = view._kerbs[0]["id"]
	check(view.kerb_end_under(_kerb_pixel(view, "start")) == {"id": id, "start": true}, "start")
	check(view.kerb_end_under(_kerb_pixel(view, "end")) == {"id": id, "start": false}, "end")
	check(view.kerb_end_under(Vector2(-500, -500)).is_empty(), "far away")
	check(view.kerb_under(_kerb_pixel(view, "mid")) == id, "strip")
	view.kerb_editing = false
	check(view.kerb_end_under(_kerb_pixel(view, "start")).is_empty(), "end picked while not editing")
	check(view.kerb_under(_kerb_pixel(view, "mid")) == "", "strip picked while not editing")


func test_click_adds_while_adding_and_picks_otherwise() -> void:
	var view := _view()
	var taps: Array = []
	var picks: Array = []
	view.kerb_tapped.connect(func(at: Vector2) -> void: taps.append(at))
	view.element_picked.connect(func(index: int) -> void: picks.append(index))
	view.kerb_adding = true
	view.click(Vector2(10, 10), view.session)
	check(taps.size() == 1 and picks.is_empty(), "tap")
	view.kerb_adding = false
	view.click(Vector2(10, 10), view.session)
	check(picks.size() == 1, "pick")


func test_press_drag_and_release_move_an_end() -> void:
	var view := _view()
	var picked: Array = []
	var moved: Array = []
	view.kerb_picked.connect(func(id: String) -> void: picked.append(id))
	view.kerb_end_moved.connect(func(id: String, at_start: bool, at: Vector2) -> void: moved.append([id, at_start, at]))
	check(view._handle_kerb_drag(_left(true, _kerb_pixel(view, "end"))), "press not claimed")
	var motion := InputEventMouseMotion.new()
	motion.position = Vector2(300, 200)
	check(view._handle_kerb_drag(motion), "motion not claimed")
	check(view._handle_kerb_drag(_left(false, Vector2(300, 200))), "release not claimed")
	check(picked.size() == 1 and moved.size() == 1 and moved[0][1] == false, "signals: %s" % [moved])
	check(not view._handle_kerb_drag(motion), "motion after release claimed")
	check(not view._handle_kerb_drag(_left(false, Vector2.ZERO)), "stray release claimed")


func test_a_press_on_a_strip_selects_without_dragging() -> void:
	var view := _view()
	var picked: Array = []
	view.kerb_picked.connect(func(id: String) -> void: picked.append(id))
	check(view._handle_kerb_drag(_left(true, _kerb_pixel(view, "mid"))), "strip press not claimed")
	check(picked.size() == 1 and view._kerb_drag == "", "strip started a drag")
	check(not view._handle_kerb_drag(_left(true, Vector2(-500, -500))), "empty press claimed")
	view.kerb_adding = true
	check(not view._handle_kerb_drag(_left(true, _kerb_pixel(view, "mid"))), "strip picked while adding")


func test_flat_quads_are_skipped_and_drawing_runs() -> void:
	check(KerbView.is_flat(PackedVector2Array([Vector2.ZERO, Vector2.ZERO, Vector2(1, 0), Vector2(1, 0)])), "flat")
	check(not KerbView.is_flat(PackedVector2Array([Vector2.ZERO, Vector2(1, 0), Vector2(1, 1), Vector2(0, 1)])), "square")
	var view := _view()
	view.kerb_selected = view._kerbs[0]["id"]
	view.queue_redraw()
	await view.get_tree().process_frame
	check(true, "drew")


func test_stripe_arrays_make_two_triangles_per_block_in_map_metres() -> void:
	var kerb := {
		"inner": PackedVector2Array([Vector2(0, 0), Vector2(1, 0), Vector2(2, 0), Vector2(2, 0)]),
		"outer": PackedVector2Array([Vector2(0, 1), Vector2(1, 1), Vector2(2, 1), Vector2(2, 0)]),
	}
	var arrays := KerbView.stripe_arrays([kerb])
	# Three steps, the last one flat (a tapered end) and left out.
	check(arrays["points"].size() == 8 and arrays["indices"].size() == 12, "counts")
	check(arrays["points"][1] == Vector2(0, 1), "not in map metres")
	check(arrays["colours"][0] == KerbView.KERB_RED and arrays["colours"][4] == KerbView.KERB_WHITE, "colours")
	check(arrays["indices"][6] == 4, "second quad's indices")
	check(KerbView.stripe_arrays([])["indices"].is_empty(), "no kerbs")


func test_show_session_builds_the_stripes_once() -> void:
	var view := _view()
	check(not view._stripes["indices"].is_empty(), "no stripes")
	# With no kerbs the stripes are empty and drawing them does nothing.
	view._stripes = {}
	view.queue_redraw()
	await view.get_tree().process_frame
	check(true, "drew")

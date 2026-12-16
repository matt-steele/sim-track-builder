## Unit tests for ui/tree_view.gd.
extends "res://tests/unit_test.gd"

const TreeView := preload("res://ui/tree_view.gd")
const Helpers := preload("res://tests/helpers.gd")


## A 600 by 400 view of the stadium with one tree band, fitted, with tree editing on.
func _view() -> Control:
	var view: Control = add(TreeView.new())
	view.size = Vector2(600, 400)
	view.session = Helpers.stadium()
	Helpers.add_tree_band(view.session)
	view.tree_editing = true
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


## The pixel of the first band's `end` handle (`start` or `end`).
func _handle_pixel(view: Control, end: String) -> Vector2:
	return view.camera.to_view(view._bands[0][end])


## A pixel inside the first band: the middle of its outline's first and last points' mid-depth, a third along.
func _inside_pixel(view: Control) -> Vector2:
	var outline: PackedVector2Array = view._bands[0]["outline"]
	var n := outline.size()
	var near := outline[n / 6]
	var far := outline[n - 1 - n / 6]
	return view.camera.to_view((near + far) / 2.0)


func test_show_session_takes_the_bands_and_fetches_trees_when_asked() -> void:
	var view := _view()
	check(view._bands.size() == 1 and view._trees.is_empty(), "bands, or trees fetched early")
	var trees: Dictionary = view.trees()
	check(trees["points"].size() > 0 and trees["points"].size() == trees["species"].size(), "trees")
	view.show_session(view.session)
	check(view._trees.is_empty(), "trees kept after a change")


func test_handles_and_bands_are_picked_only_while_editing() -> void:
	var view := _view()
	var id: String = view._bands[0]["id"]
	check(view.tree_handle_under(_handle_pixel(view, "start")) == id + "/start", "start handle")
	check(view.tree_handle_under(_handle_pixel(view, "end")) == id + "/end", "end handle")
	check(view.tree_band_under(_inside_pixel(view)) == id, "band")
	check(view.tree_band_under(Vector2(-500, -500)) == "", "far away")
	view.tree_editing = false
	check(view.tree_handle_under(_handle_pixel(view, "start")) == "", "handle picked while not editing")
	check(view.tree_band_under(_inside_pixel(view)) == "", "band picked while not editing")


func test_click_adds_while_adding_and_picks_otherwise() -> void:
	var view := _view()
	var taps: Array = []
	var picks: Array = []
	view.tree_tapped.connect(func(at: Vector2) -> void: taps.append(at))
	view.element_picked.connect(func(index: int) -> void: picks.append(index))
	view.tree_adding = true
	view.click(Vector2(10, 10), view.session)
	check(taps.size() == 1 and picks.is_empty(), "tap")
	view.tree_adding = false
	view.click(Vector2(10, 10), view.session)
	check(picks.size() == 1, "pick")


func test_press_drag_and_release_move_an_end() -> void:
	var view := _view()
	var picked: Array = []
	var moved: Array = []
	view.tree_band_picked.connect(func(id: String) -> void: picked.append(id))
	view.tree_handle_moved.connect(func(handle: String, _at: Vector2) -> void: moved.append(handle))
	var at := _handle_pixel(view, "end")
	check(view._handle_tree_drag(_left(true, at)), "press not claimed")
	var motion := InputEventMouseMotion.new()
	motion.position = at + Vector2(20, 0)
	view._gui_input(motion)
	check(picked == [view._bands[0]["id"]] and moved.size() == 1, "drag not reported")
	check(moved[0].ends_with("/end"), "wrong handle")
	check(view._handle_tree_drag(_left(false, at)), "release not claimed")
	check(not view._handle_tree_drag(_left(false, at)), "second release claimed")
	check(not view._handle_tree_drag(_left(true, Vector2(-500, -500))), "empty press claimed")
	check(not view._handle_tree_drag(motion), "motion without a drag claimed")


func test_a_press_inside_a_band_selects_it_without_a_drag() -> void:
	var view := _view()
	var picked: Array = []
	view.tree_band_picked.connect(func(id: String) -> void: picked.append(id))
	check(view._handle_tree_drag(_left(true, _inside_pixel(view))), "press not claimed")
	check(picked.size() == 1 and view._tree_drag == "", "not picked, or dragging")


func test_colours_and_drawing() -> void:
	check(TreeView.tree_colour(0) == TreeView.TREE_COLOURS[0], "species colour")
	check(TreeView.tree_colour(99) == Color.WHITE and TreeView.tree_colour(-1) == Color.WHITE, "unknown colour")
	var view := _view()
	view.tree_selected = view._bands[0]["id"]
	view.tree_adding = true
	view.tree_has_first = true
	view.queue_redraw()
	await view.get_tree().process_frame
	check(not view._trees.is_empty(), "trees not drawn while editing")
	view.tree_editing = false
	view._bands.append({"id": "t9", "outline": PackedVector2Array(), "error": "gone"})
	view.queue_redraw()
	await view.get_tree().process_frame
	check(true, "drawing raised no error")

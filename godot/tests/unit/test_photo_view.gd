## Unit tests for ui/photo_view.gd.
extends "res://tests/unit_test.gd"

const PhotoView := preload("res://ui/photo_view.gd")
const PhotoImage := preload("res://ui/photo_image.gd")
const Helpers := preload("res://tests/helpers.gd")


## A 600 by 400 view of the stadium with a photo, fitted, with photo editing on.
func _view() -> Control:
	var view: Control = add(PhotoView.new())
	view.size = Vector2(600, 400)
	view.session = Helpers.stadium()
	var image := Image.create_empty(200, 100, false, Image.FORMAT_RGB8)
	image.fill(Color.OLIVE)
	var bytes := PhotoImage.encode(image, 0.85)
	check(view.session.load_photo(bytes, PhotoImage.JPEG_TYPE, 200, 100) == "", "photo")
	view.photo_editing = true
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


func test_show_session_decodes_the_texture_once_per_image() -> void:
	var view := _view()
	check(view._photo_texture != null, "no texture")
	var texture: ImageTexture = view._photo_texture
	view.show_session(view.session)
	check(view._photo_texture == texture, "decoded again")
	view.session.remove_photo()
	view.show_session(view.session)
	check(view._photo_texture == null and view._photo_asset == "", "texture kept")


func test_anchor_pushes_away_from_the_centre() -> void:
	check(PhotoView.anchor(Vector2(10, 0), Vector2.ZERO, 5.0) == Vector2(15, 0), "pushed")
	check(PhotoView.anchor(Vector2.ZERO, Vector2.ZERO, 5.0) == Vector2.ZERO, "at the centre")


func test_handles_sit_outside_the_frame_and_pick() -> void:
	var view := _view()
	var handles: Dictionary = view.photo_handle_pixels()
	var names := TrackSession.photo_handles()
	check(handles.size() == 3, "three handles")
	for name in names:
		check(view.photo_handle_under(handles[name]) == name, "pick " + name)
	check(view.photo_handle_under(Vector2(-999, -999)) == "", "far away")
	# Locked, hidden or not editing: no handles.
	view.session.set_photo_locked(true)
	view.show_session(view.session)
	check(view.photo_handle_under(handles[names[0]]) == "", "locked")
	view.session.set_photo_locked(false)
	view.photo_editing = false
	view.show_session(view.session)
	check(not view.photo_handles_live(), "not editing")
	view.session.remove_photo()
	view.show_session(view.session)
	check(view.photo_handle_pixels().is_empty(), "handles without a photo")


func test_press_drag_and_release_report_a_handle_drag() -> void:
	var view := _view()
	var started: Array = []
	var moved: Array = []
	var ended: Array = []
	view.photo_drag_started.connect(func(handle: String, at: Vector2) -> void: started.append(handle))
	view.photo_dragged.connect(func(at: Vector2) -> void: moved.append(at))
	view.photo_drag_ended.connect(func() -> void: ended.append(true))
	var at: Vector2 = view.photo_handle_pixels()[TrackSession.photo_handles()[0]]
	check(view._handle_photo_drag(_left(true, at)), "press not claimed")
	var motion := InputEventMouseMotion.new()
	motion.position = at + Vector2(20, 0)
	view._gui_input(motion)
	check(started == [TrackSession.photo_handles()[0]] and moved.size() == 1, "drag not reported")
	check(view._handle_photo_drag(_left(false, at)) and ended.size() == 1, "release not claimed")
	check(not view._handle_photo_drag(_left(false, at)), "second release claimed")
	check(not view._handle_photo_drag(_left(true, Vector2(-999, -999))), "empty press claimed")
	check(not view._handle_photo_drag(motion), "motion without a drag claimed")


func test_click_marks_while_marking_and_picks_otherwise() -> void:
	var view := _view()
	var marks: Array = []
	var picks: Array = []
	view.photo_marked.connect(func(at: Vector2) -> void: marks.append(at))
	view.element_picked.connect(func(index: int) -> void: picks.append(index))
	view.photo_marking = true
	view.click(Vector2(10, 10), view.session)
	check(marks.size() == 1 and picks.is_empty(), "mark")
	view.photo_marking = false
	view.click(Vector2(10, 10), view.session)
	check(picks.size() == 1, "pick")


func test_click_drops_a_trace_point_while_tracing_before_marking() -> void:
	var view := _view()
	var traced: Array = []
	var marks: Array = []
	view.trace_clicked.connect(func(at: Vector2) -> void: traced.append(at))
	view.photo_marked.connect(func(at: Vector2) -> void: marks.append(at))
	view.trace_active = true
	view.photo_marking = true
	view.click(Vector2(10, 10), view.session)
	check(traced.size() == 1 and marks.is_empty(), "trace point")
	check(traced[0] == view.camera.to_map(Vector2(10, 10)), "at the click")


func test_drawing_every_state() -> void:
	var view := _view()
	view.trace_points = PackedVector2Array([Vector2(0, 0), Vector2(40, 0), Vector2(40, 30)])
	view.queue_redraw()
	await view.get_tree().process_frame
	view.trace_points = PackedVector2Array([Vector2(0, 0)])
	view.photo_marking = true
	view.photo_marks = PackedVector2Array([Vector2(0, 0), Vector2(50, 0)])
	view.queue_redraw()
	await view.get_tree().process_frame
	view.photo_marks = PackedVector2Array([Vector2(0, 0)])
	view.session.set_photo_hidden(true)
	view.show_session(view.session)
	view.queue_redraw()
	await view.get_tree().process_frame
	view.session.set_photo_hidden(false)
	view.session.set_photo_locked(true)
	view.show_session(view.session)
	view.queue_redraw()
	await view.get_tree().process_frame
	check(true, "drawing raised no error")

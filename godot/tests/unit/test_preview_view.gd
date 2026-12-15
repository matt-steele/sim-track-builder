## Unit tests for ui/preview3d/preview_view.gd.
extends "res://tests/unit_test.gd"

const PreviewView := preload("res://ui/preview3d/preview_view.gd")
const Helpers := preload("res://tests/helpers.gd")


## A 600 by 400 preview showing the stadium.
func _view() -> SubViewportContainer:
	var view: SubViewportContainer = add(PreviewView.new())
	view.size = Vector2(600, 400)
	view.show_session(Helpers.stadium())
	return view


## A mouse button event at `at`.
func _button(index: MouseButton, pressed: bool, at := Vector2.ZERO, shift := false) -> InputEventMouseButton:
	var e := InputEventMouseButton.new()
	e.button_index = index
	e.pressed = pressed
	e.position = at
	e.shift_pressed = shift
	return e


## A mouse motion event at `at`, moved by `relative`.
func _motion(at: Vector2, relative := Vector2.ZERO) -> InputEventMouseMotion:
	var e := InputEventMouseMotion.new()
	e.position = at
	e.relative = relative
	return e


## Clicks the ground well outside the stadium so the handle is placed there.
func _place_handle(view: SubViewportContainer) -> void:
	var pixel: Vector2 = view.camera.unproject_position(view.orbit.target + Vector3(0, 0, -200))
	view.handle_input(_button(MOUSE_BUTTON_LEFT, true, pixel))
	view.handle_input(_button(MOUSE_BUTTON_LEFT, false, pixel))


func test_init_builds_the_scene() -> void:
	var view: SubViewportContainer = add(PreviewView.new())
	check(view.stretch and view.viewport.own_world_3d, "viewport")
	check(view.camera.get_parent() == view.viewport and view.handle.get_parent() == view.viewport, "camera or handle")
	check(view._hint.text == PreviewView.HINT_TEXT, "hint")


func test_environment_sets_the_sky() -> void:
	var view: SubViewportContainer = add(PreviewView.new())
	var world: WorldEnvironment = view._environment()
	check(world.environment.background_color == PreviewView.SKY, "sky")
	world.free()


func test_show_session_draws_and_frames_when_visible() -> void:
	var view := _view()
	check(view.tiles.size() == view.preview.tile_columns() * view.preview.tile_rows(), "tiles")
	check(view.tiles[0].mesh != null and view.road.mesh != null, "meshes")
	check(view.orbit.distance > 100.0, "not framed")


func test_hidden_preview_waits_until_shown() -> void:
	var view: SubViewportContainer = add(PreviewView.new())
	view.visible = false
	view.show_session(Helpers.stadium())
	check(view.tiles.is_empty() and view._dirty, "drew while hidden")
	view.visible = true
	view._notification(Control.NOTIFICATION_VISIBILITY_CHANGED)
	check(not view.tiles.is_empty() and not view._dirty, "not drawn when shown")


func test_rebuild_reports_errors_and_reuses_tiles() -> void:
	var view: SubViewportContainer = add(PreviewView.new())
	check(view.rebuild() == "no track", "no track")
	view.show_session(Helpers.stadium())
	var first: MeshInstance3D = view.tiles[0]
	check(view.rebuild() == "" and view.tiles[0] == first, "tiles not reused")


func test_rebuild_tiles_trims_extra_tiles() -> void:
	var view := _view()
	var count: int = view.tiles.size()
	var extra := MeshInstance3D.new()
	view._terrain_root.add_child(extra)
	view.tiles.append(extra)
	view._rebuild_tiles()
	check(view.tiles.size() == count, "extra tile kept")


func test_update_tile_ignores_bad_indexes() -> void:
	var view := _view()
	view.tiles[0].mesh = null
	view.update_tile(0)
	view.update_tile(-1)
	view.update_tile(view.tiles.size())
	check(view.tiles[0].mesh != null, "not refilled")


func test_frame_targets_the_track_and_skips_an_empty_scene() -> void:
	var view := _view()
	view.orbit.target = Vector3(9999, 0, 9999)
	view.frame()
	check(view.orbit.target.distance_to(Vector3(9999, 0, 9999)) > 100.0, "not reframed")
	var empty: SubViewportContainer = add(PreviewView.new())
	var before: Vector3 = empty.orbit.target
	empty.frame()
	check(empty.orbit.target == before, "framed nothing")


func test_apply_camera_and_sync_handle() -> void:
	var view := _view()
	view.orbit.distance = 321.0
	view._apply_camera()
	check(view.camera.transform.is_equal_approx(view.orbit.transform()), "camera")
	check(not view.handle.visible, "handle shown before it is placed")
	_place_handle(view)
	view._sync_handle()
	check(view.handle.visible, "handle hidden after placing")


func test_gui_input_and_handle_input_route_events() -> void:
	var view := _view()
	view._gui_input(_button(MOUSE_BUTTON_RIGHT, true))
	check(view._orbiting, "gui input not routed")
	var key := InputEventKey.new()
	key.pressed = true
	key.keycode = KEY_F
	check(view.handle_input(key), "F not handled")
	key.keycode = KEY_A
	check(not view.handle_input(key), "other key handled")
	check(not view.handle_input(InputEventMouseButton.new()), "button 0 handled")


func test_buttons_turn_pan_and_zoom() -> void:
	var view := _view()
	view._on_button(_button(MOUSE_BUTTON_RIGHT, true, Vector2.ZERO, true))
	check(view._panning and not view._orbiting, "shift right pans")
	view._on_button(_button(MOUSE_BUTTON_MIDDLE, false))
	check(not view._panning, "middle release")
	var d: float = view.orbit.distance
	view._on_button(_button(MOUSE_BUTTON_WHEEL_UP, true))
	check(view.orbit.distance < d, "wheel up zooms in")
	view._on_button(_button(MOUSE_BUTTON_WHEEL_DOWN, true))
	check_near(view.orbit.distance, d, "wheel down zooms out")


func test_left_click_places_then_drag_raises_the_ground() -> void:
	var view := _view()
	_place_handle(view)
	check(view.preview.has_handle(), "not placed")
	# Look at the handle from low down at the side so the knob drag is well conditioned.
	var ground: Vector3 = view.preview.handle_position()
	view.orbit.target = ground
	view.orbit.pitch = view.orbit.MIN_PITCH
	view.orbit.distance = 80.0
	view._apply_camera()
	var knob_px: Vector2 = view.camera.unproject_position(view.handle.knob_position())
	check(view._on_left(true, knob_px), "knob not grabbed")
	check(view._dragging, "not dragging")
	var up_px: Vector2 = view.camera.unproject_position(view.handle.knob_position() + Vector3(0, 5, 0))
	check(view._on_motion(_motion(up_px)), "drag not handled")
	check(view.preview.handle_position().y > 1.0, "ground not raised")
	check(view._on_left(false, up_px), "release did not end the drag")
	check(not view._dragging, "still dragging")


func test_motion_turns_pans_or_passes() -> void:
	var view := _view()
	check(not view._on_motion(_motion(Vector2.ZERO, Vector2(5, 0))), "idle motion used")
	view._orbiting = true
	var yaw: float = view.orbit.yaw
	check(view._on_motion(_motion(Vector2.ZERO, Vector2(5, 0))) and view.orbit.yaw != yaw, "orbit")
	view._orbiting = false
	view._panning = true
	var target: Vector3 = view.orbit.target
	check(view._on_motion(_motion(Vector2.ZERO, Vector2(5, 0))) and view.orbit.target != target, "pan")

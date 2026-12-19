## Unit tests for ui/preview3d/drive_mode.gd.
extends "res://tests/unit_test.gd"

const DriveMode := preload("res://ui/preview3d/drive_mode.gd")
const DriveCamera := preload("res://ui/preview3d/drive_camera.gd")
const Helpers := preload("res://tests/helpers.gd")


## A mode started on the stadium.
func _mode() -> RefCounted:
	var mode: RefCounted = DriveMode.new()
	add(mode.bar)
	check(mode.start(Helpers.stadium()), "starts on a track with a line")
	return mode


## A key press.
func _key(code: Key, shift := false, echo := false) -> InputEventKey:
	var e := InputEventKey.new()
	e.keycode = code
	e.pressed = true
	e.shift_pressed = shift
	e.echo = echo
	return e


## A mouse button event.
func _button(index: MouseButton, pressed: bool) -> InputEventMouseButton:
	var e := InputEventMouseButton.new()
	e.button_index = index
	e.pressed = pressed
	return e


func test_start_shows_the_bar_and_follows_the_line() -> void:
	var mode := _mode()
	check(mode.active and mode.bar.visible, "active")
	check(mode.camera.length > 100.0 and mode.camera.looping, "the line's length and a closed circuit")
	mode.stop()
	check(not mode.active and not mode.bar.visible, "stopped")


func test_stop_reports_once_and_pauses() -> void:
	var mode := _mode()
	var exits := [0]
	mode.exited.connect(func() -> void: exits[0] += 1)
	mode.camera.playing = true
	mode.stop()
	mode.stop()
	check(exits[0] == 1 and not mode.camera.playing, "once, paused")


func test_camera_transform_sits_above_the_road_and_is_null_off_the_line() -> void:
	var mode := _mode()
	var t: Variant = mode.camera_transform(Transform3D.IDENTITY)
	check(t != null and t.origin.y > 0.5, "eye above the road")
	mode.eye_height_m = 3.0
	var higher: Transform3D = mode.camera_transform(Transform3D.IDENTITY)
	check(higher.origin.y > t.origin.y + 1.5, "eye height follows")


func test_play_scrub_speed_and_tick() -> void:
	var mode := _mode()
	check(not mode.tick(1.0), "paused does not tick")
	mode.toggle_play()
	check(mode.camera.playing and mode.bar.play_button.text == mode.bar.PAUSE_TEXT, "playing")
	mode.set_speed(36.0)
	var before: float = mode.camera.s
	check(mode.tick(1.0) and mode.camera.s > before, "moved")
	mode.scrub_to(0.5)
	check_near(mode.camera.fraction(), 0.5, "scrubbed")
	check_near(mode.bar.scrub.value, 0.5, "bar follows")
	mode.stop()
	check(not mode.tick(1.0), "stopped does not tick")


func test_keys_steer_the_camera() -> void:
	var mode := _mode()
	mode.camera.s = 100.0
	check(mode.handle_input(_key(KEY_UP)) and mode.camera.s == 100.0 + DriveCamera.KEY_STEP_M, "forward")
	mode.handle_input(_key(KEY_LEFT))
	check_near(mode.camera.s, 100.0, "back")
	mode.handle_input(_key(KEY_RIGHT, true))
	check_near(mode.camera.s, 100.0 + DriveCamera.KEY_STEP_M * DriveMode.SHIFT_STEP_MULTIPLE, "shift goes further")
	mode.handle_input(_key(KEY_DOWN))
	mode.handle_input(_key(KEY_HOME))
	check_near(mode.camera.s, 0.0, "home")
	mode.handle_input(_key(KEY_SPACE))
	check(mode.camera.playing, "space plays")
	mode.handle_input(_key(KEY_SPACE, false, true))
	check(mode.camera.playing, "a held space does not flip")
	var kmh: float = mode.camera.speed_kmh
	mode.handle_input(_key(KEY_BRACKETRIGHT))
	check_near(mode.camera.speed_kmh, kmh + DriveCamera.SPEED_STEP_KMH, "faster")
	mode.handle_input(_key(KEY_BRACKETLEFT))
	check_near(mode.camera.speed_kmh, kmh, "slower")
	mode.camera.look_yaw = 1.0
	mode.handle_input(_key(KEY_C))
	check(mode.camera.look_yaw == 0.0, "c looks ahead")
	check(not mode.handle_input(_key(KEY_Q)), "other keys are left alone")
	check(mode.handle_input(_key(KEY_ESCAPE)) and not mode.active, "esc exits")


func test_drag_looks_around_and_the_wheel_changes_speed() -> void:
	var mode := _mode()
	var motion := InputEventMouseMotion.new()
	motion.relative = Vector2(20, 0)
	mode.handle_input(motion)
	check(mode.camera.look_yaw == 0.0, "no look without a press")
	check(mode.handle_input(_button(MOUSE_BUTTON_LEFT, true)), "press")
	mode.handle_input(motion)
	check(mode.camera.look_yaw < 0.0, "looks right")
	mode.handle_input(_button(MOUSE_BUTTON_LEFT, false))
	var turned: float = mode.camera.look_yaw
	mode.handle_input(motion)
	check(mode.camera.look_yaw == turned, "release ends the look")
	var kmh: float = mode.camera.speed_kmh
	mode.handle_input(_button(MOUSE_BUTTON_WHEEL_UP, true))
	check_near(mode.camera.speed_kmh, kmh + DriveCamera.SPEED_STEP_KMH, "wheel up speeds up")
	mode.handle_input(_button(MOUSE_BUTTON_WHEEL_DOWN, true))
	check_near(mode.camera.speed_kmh, kmh, "wheel down slows")
	check(not mode.handle_input(_button(MOUSE_BUTTON_MIDDLE, true)), "middle is not used")


func test_input_is_ignored_when_not_active_and_swallowed_when_active() -> void:
	var mode := _mode()
	mode.stop()
	check(not mode.handle_input(_key(KEY_SPACE)), "inactive ignores")
	mode.start(Helpers.stadium())
	check(mode.handle_input(InputEventMouseMotion.new()), "motion is swallowed")
	check(mode.handle_input(InputEventPanGesture.new()), "gestures are swallowed")


func test_refresh_follows_an_edited_track() -> void:
	var mode := _mode()
	var s := Helpers.stadium()
	mode.camera.s = 123.0
	mode.refresh(s)
	check(mode.active and mode.camera.s == 123.0, "still driving, same place")
	s.set_closed(false)
	mode.refresh(s)
	check(mode.active and not mode.camera.looping, "an open track does not wrap")


## The stadium with 1 km straights and a pit lane beside the first.
func _pit_session() -> TrackSession:
	var s := Helpers.stadium()
	s.set_field(0, "lengthM", 1000.0)
	s.set_field(2, "lengthM", 1000.0)
	s.add_pit_lane(0)
	return s


func test_the_pit_routes_are_offered_and_reachable() -> void:
	var mode: RefCounted = DriveMode.new()
	add(mode.bar)
	var s := _pit_session()
	check(mode.start(s) and mode.path_id == "race", "starts on the racing line")
	check(mode.bar.path_menu.visible and mode.bar.path_menu.item_count == 3, "three routes in the menu")
	check(not mode.bar.next_box.visible, "no box buttons on the line")
	var line_length: float = mode.camera.length
	check(mode.set_path("pit") and mode.path_id == "pit", "the pit lane")
	check(mode.camera.length < line_length and not mode.camera.looping and mode.camera.s == 0.0, "an open, shorter route")
	check(mode.bar.next_box.visible and mode.bar.prev_box.visible, "box buttons show")
	check(mode.camera.speed_kmh == mode.PIT_SPEED_KMH, "the lane is driven slower")
	check(not mode.set_path("nope") and mode.path_id == "pit", "an unknown route is refused")
	check(mode.next_path() == "run", "P goes on to the run")
	check(mode.next_path() == "race", "and round to the line")
	check(mode.camera.speed_kmh == DriveCamera.DEFAULT_SPEED_KMH, "the line keeps its own speed")


func test_box_jumps_move_between_boxes() -> void:
	var mode: RefCounted = DriveMode.new()
	add(mode.bar)
	mode.start(_pit_session())
	check(not mode.jump_box(true), "no boxes on the racing line")
	mode.set_path("pit")
	check(mode.jump_box(true), "to the first box")
	var first: float = mode.camera.s
	check(mode.jump_box(true) and mode.camera.s > first, "to the next")
	check(mode.jump_box(false) and is_equal_approx(mode.camera.s, first), "and back")
	check(not mode.jump_box(false), "none before the first")
	mode.camera.s = 0.0
	check(mode.handle_input(_key(KEY_B)) and mode.camera.s > 0.0, "B jumps forward")
	var at: float = mode.camera.s
	check(mode.handle_input(_key(KEY_B, true)) and mode.camera.s <= at, "Shift+B jumps back, or stays at the first box")
	check(mode.handle_input(_key(KEY_P)) and mode.path_id == "run", "P picks the next route")
	mode.bar.box_jumped.emit(true)
	mode.bar.path_selected.emit("race")
	check(mode.path_id == "race", "the menu picks a route")


func test_a_pit_route_that_goes_falls_back_to_the_line() -> void:
	var mode: RefCounted = DriveMode.new()
	add(mode.bar)
	var s := _pit_session()
	mode.start(s)
	mode.set_path("pit")
	s.remove_pit_lane()
	mode.refresh(s)
	check(mode.active and mode.path_id == "race" and not mode.bar.path_menu.visible, "back on the line")
	var again: RefCounted = DriveMode.new()
	add(again.bar)
	again.start(_pit_session())
	again.set_path("run")
	again.stop()
	again.start(_pit_session())
	check(again.path_id == "race" and again.camera.s == 0.0, "a new drive starts on the line")

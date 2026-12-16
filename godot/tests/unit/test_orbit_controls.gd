## Unit tests for ui/preview3d/orbit_controls.gd.
extends "res://tests/unit_test.gd"

const OrbitCamera := preload("res://ui/preview3d/orbit_camera.gd")
const OrbitControls := preload("res://ui/preview3d/orbit_controls.gd")


## Controls steering a fresh camera.
func _controls() -> RefCounted:
	return OrbitControls.new(OrbitCamera.new())


## A mouse button event.
func _button(index: MouseButton, pressed: bool, shift := false) -> InputEventMouseButton:
	var e := InputEventMouseButton.new()
	e.button_index = index
	e.pressed = pressed
	e.shift_pressed = shift
	return e


## A mouse move to `at` by `relative`, optionally with Alt held.
func _motion(at: Vector2, relative: Vector2, alt := false) -> InputEventMouseMotion:
	var e := InputEventMouseMotion.new()
	e.position = at
	e.relative = relative
	e.alt_pressed = alt
	return e


func test_init_keeps_the_camera() -> void:
	var cam: RefCounted = OrbitCamera.new()
	check(OrbitControls.new(cam).orbit == cam, "camera")


func test_button_wheel_zooms_and_other_buttons_set_state() -> void:
	var c := _controls()
	var d: float = c.orbit.distance
	check(c.button(_button(MOUSE_BUTTON_WHEEL_UP, true)) and c.orbit.distance < d, "wheel up")
	c.button(_button(MOUSE_BUTTON_WHEEL_DOWN, true))
	check_near(c.orbit.distance, d, "wheel down")
	check(c.button(_button(MOUSE_BUTTON_RIGHT, true, true)) and c._shift_right and not c._right, "shift right")
	check(c.button(_button(MOUSE_BUTTON_MIDDLE, true)) and c._middle, "middle")
	check(not c.button(_button(MOUSE_BUTTON_LEFT, true)), "left is the view's")


func test_left_press_becomes_a_drag_past_the_threshold() -> void:
	var c := _controls()
	c.left(true, Vector2(100, 100))
	check(not c.motion(_motion(Vector2(102, 100), Vector2(2, 0))) and not c.left_dragged(), "small move")
	var target: Vector3 = c.orbit.target
	check(c.motion(_motion(Vector2(120, 100), Vector2(18, 0))) and c.left_dragged(), "drag")
	check(c.orbit.target != target, "left drag did not pan")
	c.left(false, Vector2(120, 100))
	check(not c.left_dragged(), "release did not reset")


func test_motion_turns_with_right_or_alt_drag_and_pans_with_middle() -> void:
	var c := _controls()
	check(not c.motion(_motion(Vector2.ZERO, Vector2(5, 0))), "idle motion used")
	c.button(_button(MOUSE_BUTTON_RIGHT, true))
	var yaw: float = c.orbit.yaw
	check(c.motion(_motion(Vector2.ZERO, Vector2(5, 0))) and c.orbit.yaw != yaw, "right turns")
	c.button(_button(MOUSE_BUTTON_RIGHT, false))
	c.left(true, Vector2.ZERO)
	yaw = c.orbit.yaw
	c.motion(_motion(Vector2(20, 0), Vector2(20, 0), true))
	check(c.orbit.yaw != yaw, "alt drag turns")
	c.left(false, Vector2.ZERO)
	c.button(_button(MOUSE_BUTTON_MIDDLE, true))
	var target: Vector3 = c.orbit.target
	check(c.motion(_motion(Vector2.ZERO, Vector2(5, 0))) and c.orbit.target != target, "middle pans")


func test_gesture_pinch_scroll_shift_and_cmd() -> void:
	var c := _controls()
	var d: float = c.orbit.distance
	var pinch := InputEventMagnifyGesture.new()
	pinch.factor = 2.0
	check(c.gesture(pinch), "pinch")
	check_near(c.orbit.distance, d / 2.0, "pinch zoom")
	pinch.factor = 0.0
	check(c.gesture(pinch) and is_equal_approx(c.orbit.distance, d / 2.0), "zero pinch ignored")
	var scroll := InputEventPanGesture.new()
	scroll.delta = Vector2(1, 0)
	var target: Vector3 = c.orbit.target
	check(c.gesture(scroll) and c.orbit.target != target, "scroll pans")
	scroll.shift_pressed = true
	var yaw: float = c.orbit.yaw
	check(c.gesture(scroll) and c.orbit.yaw != yaw, "shift scroll turns")
	scroll.shift_pressed = false
	scroll.meta_pressed = true
	scroll.delta = Vector2(0, 1)
	d = c.orbit.distance
	check(c.gesture(scroll) and c.orbit.distance > d, "cmd scroll zooms")
	check(not c.gesture(InputEventKey.new()), "a key is no gesture")


func test_wheel_zooms_toward_the_cursor_when_the_view_can_find_the_ground() -> void:
	var c := _controls()
	var point := Vector3(200, 0, 0)
	c.ground_at = func(_pixel: Vector2) -> Variant: return point
	var target: Vector3 = c.orbit.target
	var event := _button(MOUSE_BUTTON_WHEEL_UP, true)
	event.position = Vector2(5, 5)
	c.button(event)
	check(not c.orbit.target.is_equal_approx(target), "the target moved toward the point")
	check(c.orbit.target.x > target.x, "toward the cursor's ground")


func test_zoom_falls_back_to_the_target_over_the_sky() -> void:
	var c := _controls()
	c.ground_at = func(_pixel: Vector2) -> Variant: return null
	var target: Vector3 = c.orbit.target
	var d: float = c.orbit.distance
	c.button(_button(MOUSE_BUTTON_WHEEL_UP, true))
	check(c.orbit.distance < d and c.orbit.target.is_equal_approx(target), "plain zoom")
	var pinch := InputEventMagnifyGesture.new()
	pinch.factor = 2.0
	c.gesture(pinch)
	check(c.orbit.target.is_equal_approx(target), "pinch zooms about the target too")

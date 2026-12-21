## Unit tests for addons/stbg_viewer/viewer_camera.gd.
extends "res://tests/unit_test.gd"

const ViewerCamera := preload("res://addons/stbg_viewer/viewer_camera.gd")
const ViewerInput := preload("res://addons/stbg_viewer/viewer_input.gd")


func test_init_sets_the_wide_clip_range() -> void:
	var camera: Camera3D = add(ViewerCamera.new())
	check_near(camera.far, ViewerCamera.FAR_PLANE, "far plane")
	check_near(camera.near, ViewerCamera.NEAR_PLANE, "near plane")


func test_clamp_pitch_limits_both_ways() -> void:
	check_near(ViewerCamera.clamp_pitch(10.0), ViewerCamera.PITCH_LIMIT, "up")
	check_near(ViewerCamera.clamp_pitch(-10.0), -ViewerCamera.PITCH_LIMIT, "down")
	check_near(ViewerCamera.clamp_pitch(0.2), 0.2, "within")


func test_scaled_speed_steps_and_stays_in_range() -> void:
	check_near(ViewerCamera.scaled_speed(10.0, 1), 10.0 * ViewerCamera.SPEED_STEP, "faster")
	check_near(ViewerCamera.scaled_speed(10.0, -1), 10.0 / ViewerCamera.SPEED_STEP, "slower")
	check_near(ViewerCamera.scaled_speed(ViewerCamera.MAX_SPEED, 5), ViewerCamera.MAX_SPEED, "top")
	check_near(ViewerCamera.scaled_speed(ViewerCamera.MIN_SPEED, -5), ViewerCamera.MIN_SPEED, "bottom")


func test_speed_factor_prefers_fast() -> void:
	check_near(ViewerCamera.speed_factor(true, true), ViewerCamera.FAST_FACTOR, "fast wins")
	check_near(ViewerCamera.speed_factor(false, true), ViewerCamera.SLOW_FACTOR, "slow")
	check_near(ViewerCamera.speed_factor(false, false), 1.0, "plain")


func test_move_vector_follows_the_camera_but_up_is_world_up() -> void:
	# Turned a quarter to the left, "forward" (-z) points along -x.
	var basis := Basis.from_euler(Vector3(0.0, PI / 2.0, 0.0))
	var forward := ViewerCamera.move_vector(basis, Vector3(0.0, 0.0, -1.0))
	check_near(forward.x, -1.0, "forward x")
	var up := ViewerCamera.move_vector(basis, Vector3(0.0, 1.0, 0.0))
	check(up.is_equal_approx(Vector3.UP), "up is world up")


func test_look_turns_and_clamps_the_pitch() -> void:
	var camera: Camera3D = add(ViewerCamera.new())
	camera.look(Vector2(100.0, 0.0))
	check_near(camera.yaw, -100.0 * ViewerCamera.LOOK_SENSITIVITY, "yaw")
	camera.look(Vector2(0.0, -1.0e6))
	check_near(camera.pitch, ViewerCamera.PITCH_LIMIT, "pitch is clamped")


func test_fly_moves_by_speed_and_time() -> void:
	var camera: Camera3D = add(ViewerCamera.new())
	camera.fly(0.5, Vector3(0.0, 0.0, -1.0), false, false)
	check_near(camera.position.z, -0.5 * ViewerCamera.START_SPEED, "moved forward")


func test_frame_looks_at_the_centre_from_a_distance() -> void:
	var camera: Camera3D = add(ViewerCamera.new())
	camera.frame(AABB(Vector3(-50.0, 0.0, -50.0), Vector3(100.0, 10.0, 100.0)))
	var centre := Vector3(0.0, 5.0, 0.0)
	check(camera.position.distance_to(centre) > 10.0, "stands back")
	var ahead := -camera.global_transform.basis.z
	check(ahead.dot((centre - camera.position).normalized()) > 0.99, "looks at the centre")
	# An empty box changes nothing.
	var before := camera.position
	camera.frame(AABB())
	check(camera.position == before, "empty box leaves the camera")


func test_read_keys_is_zero_with_nothing_held() -> void:
	ViewerInput.register()
	check(ViewerCamera.read_keys() == Vector3.ZERO, "no keys")


func test_process_does_not_move_a_camera_that_is_not_looking() -> void:
	var camera: Camera3D = add(ViewerCamera.new())
	camera._process(1.0)
	check(camera.position == Vector3.ZERO, "stayed put")


func test_input_right_button_toggles_look_and_wheel_changes_speed() -> void:
	var camera: Camera3D = add(ViewerCamera.new())
	var press := InputEventMouseButton.new()
	press.button_index = MOUSE_BUTTON_RIGHT
	press.pressed = true
	camera._unhandled_input(press)
	check(camera.looking, "looking while held")
	var motion := InputEventMouseMotion.new()
	motion.relative = Vector2(10.0, 0.0)
	camera._unhandled_input(motion)
	check(camera.yaw != 0.0, "motion turned the view")
	press.pressed = false
	camera._unhandled_input(press)
	check(not camera.looking, "released")
	var wheel := InputEventMouseButton.new()
	wheel.button_index = MOUSE_BUTTON_WHEEL_UP
	wheel.pressed = true
	camera._unhandled_input(wheel)
	check_near(camera.speed, ViewerCamera.START_SPEED * ViewerCamera.SPEED_STEP, "wheel up")
	wheel.button_index = MOUSE_BUTTON_WHEEL_DOWN
	camera._unhandled_input(wheel)
	check_near(camera.speed, ViewerCamera.START_SPEED, "wheel down")


func test_place_at_driver_sits_at_eye_height_looking_along_forward() -> void:
	var camera: Camera3D = add(ViewerCamera.new())
	camera.place_at_driver(Vector3(10.0, 5.0, 20.0), Vector3(1.0, 0.3, 0.0))
	check_near(camera.position.y, 5.0 + ViewerCamera.DRIVER_EYE_HEIGHT_M, "eye height")
	var look: Vector3 = -camera.basis.z
	check_near(look.x, 1.0, "looks along +x")
	check_near(look.y, 0.0, "level")


func test_place_at_driver_keeps_heading_for_zero_forward() -> void:
	var camera: Camera3D = add(ViewerCamera.new())
	camera.place_at_driver(Vector3.ZERO, Vector3.ZERO)
	check_near(camera.yaw, 0.0, "heading unchanged")


func test_warm_up_headings_are_evenly_spaced_round_the_start() -> void:
	var headings := ViewerCamera.warm_up_headings(1.0, 4)
	check(headings.size() == 4 and is_equal_approx(headings[0], 1.0), "starts at the heading")
	check(is_equal_approx(headings[1] - headings[0], TAU / 4.0), "even steps")


func test_warm_up_outside_the_tree_does_nothing() -> void:
	var camera := ViewerCamera.new()
	camera.yaw = 0.5
	camera.warm_up()
	check(is_equal_approx(camera.yaw, 0.5), "heading untouched")
	camera.free()


func test_overview_points_ring_the_box() -> void:
	var box := AABB(Vector3(-50, 0, -50), Vector3(100, 10, 100))
	var points := ViewerCamera.overview_points(box, 4)
	check(points.size() == 4, "one per step")
	check(points[0].y > box.get_center().y, "above the centre")
	check(is_equal_approx(points[0].distance_to(box.get_center()), points[2].distance_to(box.get_center())), "same distance")
	check(ViewerCamera.overview_points(AABB(), 4).is_empty(), "empty box")


func test_aim_places_and_looks_and_keeps_yaw_in_step() -> void:
	var camera: ViewerCamera = add(ViewerCamera.new())
	camera.aim(Vector3(0, 1, 0), Vector3(0, 1, -10))
	check(camera.position.is_equal_approx(Vector3(0, 1, 0)), "position")
	check_near(camera.yaw, 0.0, "facing -Z")
	camera.aim(Vector3(0, 1, 0), Vector3(-10, 1, 0))
	check_near(camera.yaw, PI / 2.0, "facing -X")
	camera.aim(Vector3(5, 1, 5), Vector3(5, 1, 5))
	check_near(camera.yaw, PI / 2.0, "same point keeps the heading")


func test_a_ride_ignores_the_mouse() -> void:
	var camera: ViewerCamera = add(ViewerCamera.new())
	camera.free_look = false
	var event := InputEventMouseButton.new()
	event.button_index = MOUSE_BUTTON_WHEEL_UP
	event.pressed = true
	camera._unhandled_input(event)
	check_near(camera.speed, ViewerCamera.START_SPEED, "speed unchanged")

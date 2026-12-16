## Unit tests for ui/preview3d/drive_camera.gd.
extends "res://tests/unit_test.gd"

const DriveCamera := preload("res://ui/preview3d/drive_camera.gd")


## A camera on a 1000 m line.
func _camera(wraps := true) -> RefCounted:
	var cam: RefCounted = DriveCamera.new()
	cam.set_line(1000.0, wraps)
	return cam


func test_set_line_keeps_the_eyes_in_range() -> void:
	var cam := _camera()
	cam.s = 900.0
	cam.set_line(500.0, true)
	check_near(cam.s, 400.0, "wraps on a shorter circuit")
	cam.set_line(500.0, false)
	check_near(cam.s, 400.0, "kept")
	cam.set_line(300.0, false)
	check_near(cam.s, 300.0, "held at the end of an open line")
	cam.set_line(-5.0, true)
	check_near(cam.length, 0.0, "no negative length")
	check_near(cam.s, 0.0, "no line, no distance")


func test_fraction_and_set_fraction() -> void:
	var cam := _camera()
	cam.set_fraction(0.25)
	check_near(cam.s, 250.0, "set")
	check_near(cam.fraction(), 0.25, "read")
	cam.set_fraction(3.0)
	check_near(cam.fraction(), 1.0, "clamped")
	check_near(DriveCamera.new().fraction(), 0.0, "no line")


func test_step_moves_back_and_wraps_or_holds() -> void:
	var cam := _camera()
	cam.step(-10.0)
	check_near(cam.s, 990.0, "back from the start wraps")
	var open := _camera(false)
	open.step(-10.0)
	check_near(open.s, 0.0, "open line holds its start")
	open.step(5000.0)
	check_near(open.s, 1000.0, "open line holds its end")


func test_toggle_plays_and_replays_from_the_end_of_an_open_line() -> void:
	var cam := _camera(false)
	cam.toggle()
	check(cam.playing, "playing")
	cam.toggle()
	check(not cam.playing, "paused")
	cam.s = 1000.0
	cam.toggle()
	check(cam.playing and cam.s == 0.0, "restarts from the start")


func test_advance_moves_at_the_speed_only_while_playing() -> void:
	var cam := _camera()
	cam.set_speed(36.0)
	cam.advance(1.0)
	check_near(cam.s, 0.0, "paused does not move")
	cam.playing = true
	cam.advance(2.0)
	check_near(cam.s, 20.0, "36 km/h is 10 m/s")
	var empty: RefCounted = DriveCamera.new()
	empty.playing = true
	empty.advance(1.0)
	check_near(empty.s, 0.0, "no line")


func test_an_open_line_stops_at_its_end_and_a_circuit_keeps_going() -> void:
	var open := _camera(false)
	open.playing = true
	open.s = 995.0
	open.set_speed(36.0)
	open.advance(1.0)
	check(not open.playing and open.s == 1000.0, "stops")
	var loop := _camera()
	loop.playing = true
	loop.s = 995.0
	loop.set_speed(36.0)
	loop.advance(1.0)
	check(loop.playing, "keeps playing")
	check_near(loop.s, 5.0, "wrapped")


func test_set_speed_is_held_within_the_limits() -> void:
	var cam := _camera()
	cam.set_speed(1.0)
	check_near(cam.speed_kmh, DriveCamera.MIN_SPEED_KMH, "low")
	cam.set_speed(1e6)
	check_near(cam.speed_kmh, DriveCamera.MAX_SPEED_KMH, "high")


func test_look_turns_the_head_within_limits_and_recentres() -> void:
	var cam := _camera()
	cam.look(Vector2(10, 5))
	check_near(cam.look_yaw, -10 * DriveCamera.LOOK_PER_PX, "drag right looks right")
	check_near(cam.look_pitch, -5 * DriveCamera.LOOK_PER_PX, "drag down looks down")
	cam.look(Vector2(-1e6, -1e6))
	check_near(cam.look_yaw, DriveCamera.MAX_LOOK_YAW, "yaw limit")
	check_near(cam.look_pitch, DriveCamera.MAX_LOOK_PITCH, "pitch limit")
	cam.recentre()
	check(cam.look_yaw == 0.0 and cam.look_pitch == 0.0, "centred")


func test_transform_faces_along_the_pose_and_sits_at_the_eye() -> void:
	var cam := _camera()
	var pose := {"eye": Vector3(1, 2, 3), "forward": Vector3(0, 0, -1), "up": Vector3.UP}
	var t: Transform3D = cam.transform_for(pose, Transform3D.IDENTITY)
	check(t.origin.is_equal_approx(Vector3(1, 2, 3)), "origin")
	check((-t.basis.z).is_equal_approx(Vector3(0, 0, -1)), "looks along the line")
	check(t.basis.y.is_equal_approx(Vector3.UP), "up")


func test_transform_leans_with_the_road_and_turns_with_the_head() -> void:
	var cam := _camera()
	var up := Vector3(0.2, 1.0, 0.0).normalized()
	var pose := {"eye": Vector3.ZERO, "forward": Vector3(0, 0, -1), "up": up}
	check(cam.transform_for(pose, Transform3D.IDENTITY).basis.y.is_equal_approx(up), "leans")
	cam.look_yaw = PI / 2.0
	var turned: Transform3D = cam.transform_for(
		{"eye": Vector3.ZERO, "forward": Vector3(0, 0, -1), "up": Vector3.UP}, Transform3D.IDENTITY
	)
	check((-turned.basis.z).is_equal_approx(Vector3(-1, 0, 0)), "looks left of the line")


func test_transform_follows_the_height_exaggeration() -> void:
	var cam := _camera()
	var stretch := Transform3D(Basis.from_scale(Vector3(1, 3, 1)), Vector3.ZERO)
	var pose := {"eye": Vector3(0, 2, 0), "forward": Vector3(0, 0, -1), "up": Vector3.UP}
	var t: Transform3D = cam.transform_for(pose, stretch)
	check_near(t.origin.y, 6.0, "eye stretched with the world")
	check(t.basis.y.is_equal_approx(Vector3.UP), "up stays up")

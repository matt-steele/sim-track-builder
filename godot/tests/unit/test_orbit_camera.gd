## Unit tests for ui/preview3d/orbit_camera.gd.
extends "res://tests/unit_test.gd"

const OrbitCamera := preload("res://ui/preview3d/orbit_camera.gd")


func test_eye_sits_at_the_distance_on_the_yaw_and_pitch() -> void:
	var cam: RefCounted = OrbitCamera.new()
	cam.target = Vector3(10, 0, 20)
	cam.yaw = 0.0
	cam.pitch = PI / 4.0
	cam.distance = 100.0
	var eye: Vector3 = cam.eye()
	check_near(eye.distance_to(cam.target), 100.0, "distance")
	check_near(eye.x, 10.0, "yaw 0 stays on the target's x")
	check(eye.z > 20.0 and eye.y > 0.0, "south of and above the target")


func test_transform_looks_at_the_target() -> void:
	var cam: RefCounted = OrbitCamera.new()
	var t: Transform3D = cam.transform()
	var forward := -t.basis.z
	var to_target: Vector3 = (cam.target - t.origin).normalized()
	check_near(forward.dot(to_target), 1.0, "not looking at the target")


func test_orbit_turns_and_clamps_the_tilt() -> void:
	var cam: RefCounted = OrbitCamera.new()
	var yaw: float = cam.yaw
	cam.orbit(Vector2(10, 0))
	check_near(cam.yaw, yaw - 10 * OrbitCamera.ORBIT_PER_PX, "yaw")
	cam.orbit(Vector2(0, 1e6))
	check(cam.pitch == OrbitCamera.MAX_PITCH, "pitch not clamped high")
	cam.orbit(Vector2(0, -1e6))
	check(cam.pitch == OrbitCamera.MIN_PITCH, "pitch not clamped low")


func test_zoom_scales_and_clamps_the_distance() -> void:
	var cam: RefCounted = OrbitCamera.new()
	cam.distance = 100.0
	cam.zoom(0.5)
	check_near(cam.distance, 50.0, "zoom in")
	cam.zoom(1e9)
	check(cam.distance == OrbitCamera.MAX_DISTANCE, "not clamped far")
	cam.zoom(0.0)
	check(cam.distance == OrbitCamera.MIN_DISTANCE, "not clamped near")


func test_pan_moves_the_target_across_the_ground() -> void:
	# Looking north (yaw 0): dragging right moves the target west, dragging down moves it north.
	var cam: RefCounted = OrbitCamera.new()
	cam.yaw = 0.0
	cam.pan(Vector2(10, 0))
	check(cam.target.x < 0.0 and is_zero_approx(cam.target.y), "drag right")
	cam.target = Vector3.ZERO
	cam.pan(Vector2(0, 10))
	check(cam.target.z < 0.0, "drag down")


func test_frame_centres_and_backs_off() -> void:
	var cam: RefCounted = OrbitCamera.new()
	cam.frame(AABB(Vector3(0, 0, 0), Vector3(200, 0, 100)))
	check(cam.target == Vector3(100, 0, 50), "not centred")
	check_near(cam.distance, Vector3(200, 0, 100).length() * 0.5 * OrbitCamera.FRAME_FACTOR, "distance")


func test_frame_sets_zoom_limits_from_the_framed_size() -> void:
	var cam: RefCounted = OrbitCamera.new()
	cam.frame(AABB(Vector3(0, 0, 0), Vector3(2000, 0, 1000)))
	check(cam.min_distance > OrbitCamera.MIN_DISTANCE, "closest zoom follows the framed size")
	check_near(cam.min_distance, cam.distance * OrbitCamera.MIN_FRAME_FRACTION, "closest fraction")
	cam.zoom(1e-9)
	check(cam.distance == cam.min_distance, "wheel cannot reach ground level")
	cam.zoom(1e9)
	check_near(cam.distance, cam.max_distance, "wheel cannot lose the track")
	check(cam.max_distance <= OrbitCamera.MAX_DISTANCE, "absolute cap")


func test_zoom_toward_keeps_the_point_under_the_cursor_in_place() -> void:
	var cam: RefCounted = OrbitCamera.new()
	cam.distance = 1000.0
	cam.min_distance = 20.0
	cam.max_distance = 20000.0
	var point := Vector3(100, 0, -50)
	var before: Vector3 = (point - cam.eye()).normalized()
	var facing_before: Vector3 = -cam.transform().basis.z
	cam.zoom_toward(0.5, point)
	check_near(cam.distance, 500.0, "distance halves")
	var after: Vector3 = (point - cam.eye()).normalized()
	check(after.is_equal_approx(before), "the point stays on the same ray from the eye")
	check((-cam.transform().basis.z).is_equal_approx(facing_before), "the view direction is unchanged")


func test_zoom_toward_stops_at_the_limit_without_drifting() -> void:
	var cam: RefCounted = OrbitCamera.new()
	cam.distance = cam.min_distance
	var target: Vector3 = cam.target
	cam.zoom_toward(0.5, Vector3(100, 0, 0))
	check(cam.target.is_equal_approx(target), "no distance change, no move")


func test_plane_hit_meets_the_plane_through_the_target() -> void:
	var cam: RefCounted = OrbitCamera.new()
	cam.target = Vector3(0, 10, 0)
	var hit: Variant = cam.plane_hit(Vector3(0, 110, 0), Vector3(0, -1, 0))
	check(hit != null and hit.is_equal_approx(Vector3(0, 10, 0)), "straight down")
	check(cam.plane_hit(Vector3(0, 110, 0), Vector3(1, 0, 0)) == null, "level ray")
	check(cam.plane_hit(Vector3(0, 110, 0), Vector3(0, 1, 0)) == null, "ray away from the plane")

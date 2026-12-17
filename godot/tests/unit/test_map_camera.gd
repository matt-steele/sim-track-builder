## Unit tests for ui/map_camera.gd.
extends "res://tests/unit_test.gd"

const MapCamera := preload("res://ui/map_camera.gd")


## A camera with a non-trivial scale, offset and rotation.
func _camera() -> RefCounted:
	var camera: RefCounted = MapCamera.new()
	camera.scale = 2.0
	camera.offset = Vector2(30, 40)
	camera.angle = 0.5
	return camera


func test_to_view_and_to_map_are_inverses() -> void:
	var camera := _camera()
	var back: Vector2 = camera.to_map(camera.to_view(Vector2(12, -7)))
	check_near(back.x, 12.0, "x")
	check_near(back.y, -7.0, "y")


func test_to_view_applies_rotation_scale_and_offset() -> void:
	var camera: RefCounted = MapCamera.new()
	camera.scale = 2.0
	camera.offset = Vector2(10, 0)
	camera.angle = PI / 2.0
	var px: Vector2 = camera.to_view(Vector2(1, 0))
	check_near(px.x, 10.0, "x")
	check_near(px.y, 2.0, "y")


func test_zoom_at_keeps_the_anchor_and_clamps() -> void:
	var camera := _camera()
	var pixel := Vector2(100, 80)
	var before: Vector2 = camera.to_map(pixel)
	camera.zoom_at(pixel, 3.0)
	var after: Vector2 = camera.to_map(pixel)
	check_near(before.x, after.x, "x moved")
	check_near(before.y, after.y, "y moved")
	camera.zoom_at(pixel, 1e9)
	check(camera.scale == MapCamera.MAX_SCALE, "not clamped")


func test_rotate_at_keeps_the_anchor_and_wraps() -> void:
	var camera := _camera()
	var pixel := Vector2(50, 60)
	var before: Vector2 = camera.to_map(pixel)
	camera.rotate_at(pixel, 4.0)
	var after: Vector2 = camera.to_map(pixel)
	check_near(before.x, after.x, "x moved")
	check_near(before.y, after.y, "y moved")
	check(camera.angle >= -PI and camera.angle <= PI, "not wrapped: %s" % camera.angle)


func test_pan_moves_the_offset() -> void:
	var camera := _camera()
	camera.pan(Vector2(1, 2))
	check(camera.offset == Vector2(31, 42), "not moved")


func test_fit_puts_points_inside_the_margin() -> void:
	var camera := _camera()
	var points := PackedVector2Array([Vector2(0, 0), Vector2(100, 0), Vector2(100, 50)])
	camera.fit(points, Vector2(400, 300), 20.0)
	for p in points:
		var px: Vector2 = camera.to_view(p)
		check(px.x >= 19.5 and px.x <= 380.5 and px.y >= 19.5 and px.y <= 280.5, "outside: %s" % px)
	var scale: float = camera.scale
	camera.fit(PackedVector2Array([Vector2.ZERO]), Vector2(400, 300), 20.0)
	check(camera.scale == scale, "fitted to one point")


func test_visible_map_box_covers_the_corners() -> void:
	var camera := _camera()
	var box: Array[Vector2] = camera.visible_map_box(Vector2(200, 100))
	for corner in [Vector2.ZERO, Vector2(200, 100), Vector2(0, 100)]:
		var p: Vector2 = camera.to_map(corner)
		check(p.x >= box[0].x - 1e-3 and p.y <= box[1].y + 1e-3, "corner outside box")


func test_to_dict_and_from_dict_round_trip() -> void:
	var original := _camera()
	var copy: RefCounted = MapCamera.new()
	check(copy.from_dict(original.to_dict()), "rejected a valid camera")
	check(copy.scale == 2.0 and copy.offset == Vector2(30, 40) and copy.angle == 0.5, "values")


func test_from_dict_rejects_bad_data_and_clamps_scale() -> void:
	var camera: RefCounted = MapCamera.new()
	check(not camera.from_dict(null) and not camera.from_dict({"scale": "x"}), "bad data accepted")
	check(camera.scale == 1.0, "changed by bad data")
	camera.from_dict({"scale": 9999.0, "offset": Vector2.ZERO, "angle": 0.0})
	check(camera.scale == MapCamera.MAX_SCALE, "scale not clamped")


func test_transform_matches_to_view() -> void:
	var camera := _camera()
	var px: Vector2 = camera.transform() * Vector2(12, -7)
	var expected: Vector2 = camera.to_view(Vector2(12, -7))
	check_near(px.x, expected.x, "x")
	check_near(px.y, expected.y, "y")


func test_center_on_puts_the_point_at_the_middle_keeping_zoom_and_turn() -> void:
	var camera := _camera()
	camera.center_on(Vector2(50, -20), Vector2(800, 600))
	var px: Vector2 = camera.to_view(Vector2(50, -20))
	check_near(px.x, 400.0, "x")
	check_near(px.y, 300.0, "y")
	check_near(camera.scale, 2.0, "scale")
	check_near(camera.angle, 0.5, "angle")

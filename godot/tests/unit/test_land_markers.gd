## Unit tests for ui/preview3d/land_markers.gd.
extends "res://tests/unit_test.gd"

const LandMarkers := preload("res://ui/preview3d/land_markers.gd")
const TerrainView := preload("res://ui/terrain_view.gd")

## Ground height used by the tests: a slope rising 0.1 m per metre east.
const SLOPE := 0.1


## Two points as TrackSession.land_points() gives them: a hill at (10, 20), a hollow at (-30, 5).
func _points() -> Array:
	return [
		{"id": "a", "at": Vector2(10, 20), "height": 3.0},
		{"id": "b", "at": Vector2(-30, 5), "height": -2.0},
	]


## The test ground's height at (`x`, `z`).
func _height(x: float, _z: float) -> float:
	return x * SLOPE


## Markers showing the two points with "b" selected, seen from close by.
func _markers() -> Node3D:
	var markers: Node3D = add(LandMarkers.new())
	markers.show_points(_points(), _height, "b", Vector3(0, 10, 0))
	return markers


## The colour a pin is drawn in.
func _colour(pin: Node3D) -> Color:
	var shaft: MeshInstance3D = pin.get_child(0)
	return shaft.material_override.albedo_color


func test_show_points_stands_a_pin_on_the_ground_at_each_point() -> void:
	var markers := _markers()
	check(markers.pins.size() == 2 and markers.get_child_count() == 2, "pin count")
	check(markers.pins[0].position.is_equal_approx(Vector3(10, 1, 20)), "pin a position")
	check(markers.pins[1].position.is_equal_approx(Vector3(-30, -3, 5)), "pin b position")
	check(_colour(markers.pins[0]) == TerrainView.point_colour(3.0), "hill colour")
	check(_colour(markers.pins[1]) == TerrainView.TERRAIN_SELECTED, "selected colour")
	check_near(markers.pins[1].scale.y, LandMarkers.SELECTED_SCALE, "selected size")
	check_near(markers.pins[0].scale.y, 1.0, "plain size")


func test_show_points_replaces_the_old_pins() -> void:
	var markers := _markers()
	var old: Node3D = markers.pins[0]
	markers.show_points(_points().slice(0, 1), _height, "", Vector3.ZERO)
	check(markers.pins.size() == 1 and old.is_queued_for_deletion(), "old pins kept")


func test_clear_removes_every_pin() -> void:
	var markers := _markers()
	markers.clear()
	check(markers.pins.is_empty(), "pins kept")


func test_rescale_grows_far_pins() -> void:
	var markers := _markers()
	var far := Vector3(10, 1, 20 + LandMarkers.FULL_SIZE_DISTANCE_M * 4.0)
	markers.rescale(far)
	check_near(markers.pins[0].scale.y, 4.0, "far pin not grown")


func test_size_for_keeps_near_pins_at_their_base_size() -> void:
	var markers := _markers()
	var pin: Node3D = markers.pins[1]
	check_near(LandMarkers.size_for(pin, pin.position + Vector3.UP), LandMarkers.SELECTED_SCALE, "near size")
	var far := pin.position + Vector3.UP * LandMarkers.FULL_SIZE_DISTANCE_M * 2.0
	check_near(LandMarkers.size_for(pin, far), LandMarkers.SELECTED_SCALE * 2.0, "far size")


func test_pin_at_picks_the_pin_on_the_ray() -> void:
	var markers := _markers()
	# Aimed level at pin a's shaft from the south, and at pin b's head from above.
	var at_a := Vector3(10, 4, 0)
	check(markers.pin_at(at_a, Vector3(0, 0, 1)) == "a", "shaft not picked")
	check(markers.pin_at(Vector3(-30, 100, 5), Vector3.DOWN) == "b", "head not picked")
	check(markers.pin_at(at_a, Vector3(1, 0, 0)) == "", "picked off the ray")


func test_pin_at_prefers_the_nearest_pin() -> void:
	var markers: Node3D = add(LandMarkers.new())
	var points := [{"id": "a", "at": Vector2(0, 0), "height": 1.0}, {"id": "b", "at": Vector2(0.5, 0), "height": 1.0}]
	markers.show_points(points, _height, "", Vector3(0, 5, -20))
	check(markers.pin_at(Vector3(0.45, 3, -20), Vector3(0, 0, 1)) == "b", "nearer pin not chosen")


func test_pin_has_a_shaft_and_a_head() -> void:
	var pin: Node3D = LandMarkers._pin(Color.RED)
	check(pin.get_child_count() == 2, "parts")
	var head: MeshInstance3D = pin.get_child(1)
	check(head.mesh is SphereMesh and head.position.y == LandMarkers.SHAFT_LENGTH_M, "head")
	check(_colour(pin) == Color.RED, "colour")
	pin.free()

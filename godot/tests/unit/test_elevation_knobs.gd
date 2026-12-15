## Unit tests for ui/preview3d/elevation_knobs.gd.
extends "res://tests/unit_test.gd"

const ElevationKnobs := preload("res://ui/preview3d/elevation_knobs.gd")

## A camera 100 m above the origin.
const CAMERA := Vector3(0, 100, 0)


## One point across a road heading +X at the origin, 10 m wide (left is -Z).
func _point(id := "h1") -> Dictionary:
	return {
		"id": id, "s": 10.0, "left": Vector3(0, 0, -5), "right": Vector3(0, 0, 5),
		"centre": Vector3.ZERO, "heading": Vector3(1, 0, 0), "left_m": 0.0, "right_m": 0.0,
		"linked": true, "grade_in": 0.0, "grade_out": 0.0,
	}


func test_show_points_builds_two_knobs_and_an_arrow_each() -> void:
	var k: Node3D = add(ElevationKnobs.new())
	k.show_points([_point("a"), _point("b")], CAMERA)
	check(k._groups.size() == 2 and k._groups[0].get_child_count() == 3, "parts")
	# Showing again replaces the old groups instead of adding to them.
	k.show_points([_point()], CAMERA)
	check(k._groups.size() == 1, "old groups kept")


func test_parts_sit_on_the_edges_and_scale_with_distance() -> void:
	var k: Node3D = add(ElevationKnobs.new())
	k.show_points([_point()], CAMERA)
	var size := ElevationKnobs.size_for(_point(), CAMERA)
	check_near(size, 100.0 * ElevationKnobs.SCREEN_FRACTION, "size")
	var group: Node3D = k._groups[0]
	check(group.get_child(0).position == Vector3(0, 0, -5) and group.get_child(1).position == Vector3(0, 0, 5), "edges")
	check_near(group.get_child(0).scale.x, size, "scale")
	k.rescale(CAMERA * 2.0)
	check_near(group.get_child(0).scale.x, size * 2.0, "rescaled")


func test_the_arrow_points_along_the_road() -> void:
	var k: Node3D = add(ElevationKnobs.new())
	k.show_points([_point()], CAMERA)
	var arrow: Node3D = k._groups[0].get_child(2)
	check(arrow.basis.y.normalized().is_equal_approx(Vector3(1, 0, 0)), "not along the heading")
	check(arrow.basis.z.normalized().is_equal_approx(Vector3.UP), "not flat")


func test_selected_point_uses_the_highlight() -> void:
	var k: Node3D = add(ElevationKnobs.new())
	k.selected = "b"
	k.show_points([_point("a"), _point("b")], CAMERA)
	var ball_of := func(i: int) -> MeshInstance3D: return k._groups[i].get_child(0).get_child(1)
	check(ball_of.call(1).material_override == k._material_selected, "selected not highlighted")
	check(ball_of.call(0).material_override == k._material, "other highlighted")


func test_part_position_and_grab_radius() -> void:
	var p := _point()
	var size := ElevationKnobs.size_for(p, CAMERA)
	check_near(ElevationKnobs.part_position(p, "left", CAMERA).y, ElevationKnobs.STALK_LENGTH * size, "left knob")
	check(ElevationKnobs.part_position(p, "right", CAMERA).z == 5.0, "right knob")
	check_near(ElevationKnobs.part_position(p, "slide", CAMERA).y, ElevationKnobs.ARROW_LIFT * size, "arrow")
	check_near(ElevationKnobs.grab_radius("left", 2.0), ElevationKnobs.KNOB_RADIUS * 2.0 * ElevationKnobs.GRAB_FACTOR, "knob radius")
	check(ElevationKnobs.grab_radius("slide", 1.0) > ElevationKnobs.grab_radius("left", 1.0), "arrow radius")


func test_part_at_finds_the_nearest_part() -> void:
	var k: Node3D = add(ElevationKnobs.new())
	var p := _point()
	k.show_points([p], CAMERA)
	# Aim from the side at each part in turn.
	for part in ["left", "right", "slide"]:
		var eye := Vector3(-60, 10, 0)
		var at := ElevationKnobs.part_position(p, part, eye)
		var found: Dictionary = k.part_at(eye, at - eye)
		check(found.get("part", "") == part and found.get("id", "") == "h1", "missed " + part)
	check(k.part_at(CAMERA, Vector3.UP).is_empty(), "hit from the sky")

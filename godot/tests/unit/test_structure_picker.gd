## Unit tests for ui/preview3d/structure_picker.gd.
extends "res://tests/unit_test.gd"

const StructurePicker := preload("res://ui/preview3d/structure_picker.gd")

## A 10 by 10 m footprint centred on the origin, counter-clockwise in (x, z).
const SQUARE := [Vector2(-5, -5), Vector2(5, -5), Vector2(5, 5), Vector2(-5, 5)]
## The ground the tests stand structures on.
const GROUND_M := 2.0


## The footprint as a packed array, optionally listed the other way round.
func _corners(reversed := false) -> PackedVector2Array:
	var points := PackedVector2Array(SQUARE)
	if reversed:
		points.reverse()
	return points


## A structure as TrackSession.structures() gives it: `id`, centred at `at`, 6 m tall.
func _structure(id: String, at: Vector2) -> Dictionary:
	var corners := PackedVector2Array()
	for corner: Vector2 in SQUARE:
		corners.append(corner + at)
	return {"id": id, "at": at, "heightM": 6.0, "corners": corners}


## The test ground: flat at GROUND_M.
func _height(_x: float, _z: float) -> float:
	return GROUND_M


func test_ray_distance_hits_the_top_from_above() -> void:
	var d := StructurePicker.ray_distance(_corners(), 0.0, 6.0, Vector3(0, 20, 0), Vector3.DOWN)
	check_near(d, 14.0, "distance to the roof")


func test_ray_distance_hits_a_side_wall() -> void:
	var d := StructurePicker.ray_distance(_corners(), 0.0, 6.0, Vector3(-30, 3, 0), Vector3.RIGHT)
	check_near(d, 25.0, "distance to the wall")


func test_ray_distance_is_the_same_for_either_winding() -> void:
	var d := StructurePicker.ray_distance(_corners(true), 0.0, 6.0, Vector3(-30, 3, 0), Vector3.RIGHT)
	check_near(d, 25.0, "reversed footprint")


func test_ray_distance_misses_beside_above_and_behind() -> void:
	check(StructurePicker.ray_distance(_corners(), 0.0, 6.0, Vector3(20, 20, 0), Vector3.DOWN) < 0.0, "beside")
	check(StructurePicker.ray_distance(_corners(), 0.0, 6.0, Vector3(-30, 9, 0), Vector3.RIGHT) < 0.0, "over the top")
	check(StructurePicker.ray_distance(_corners(), 0.0, 6.0, Vector3(30, 3, 0), Vector3.RIGHT) < 0.0, "pointing away")
	check(StructurePicker.ray_distance(_corners(), 0.0, 6.0, Vector3(-30, 3, 20), Vector3.RIGHT) < 0.0, "parallel and outside")


func test_ray_distance_from_inside_is_zero_and_a_flat_footprint_misses() -> void:
	check_near(StructurePicker.ray_distance(_corners(), 0.0, 6.0, Vector3(0, 3, 0), Vector3.RIGHT), 0.0, "inside")
	check(StructurePicker.ray_distance(PackedVector2Array([Vector2.ZERO, Vector2.ONE]), 0.0, 6.0, Vector3(0, 20, 0), Vector3.DOWN) < 0.0, "no area")


func test_pick_returns_the_nearest_structure_on_the_ray() -> void:
	var structures := [_structure("far", Vector2(40, 0)), _structure("near", Vector2(0, 0))]
	var origin := Vector3(-30, GROUND_M + 3.0, 0)
	check(StructurePicker.pick(structures, _height, origin, Vector3.RIGHT) == "near", "nearest first")
	check(StructurePicker.pick(structures, _height, Vector3(40, 30, 0), Vector3.DOWN) == "far", "from above")


func test_pick_misses_when_the_ray_clears_everything() -> void:
	var structures := [_structure("a", Vector2.ZERO)]
	check(StructurePicker.pick(structures, _height, Vector3(0, 40, 50), Vector3.DOWN) == "", "beside")
	check(StructurePicker.pick([], _height, Vector3(0, 40, 0), Vector3.DOWN) == "", "no structures")
	# A ray under the sunken foot passes beneath the structure.
	check(StructurePicker.pick(structures, _height, Vector3(-30, GROUND_M - 2.0, 0), Vector3.RIGHT) == "", "below the foot")

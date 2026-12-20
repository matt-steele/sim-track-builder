## Unit tests for addons/stbg_runtime/loader/instance_lods.gd.
extends "res://tests/unit_test.gd"

const Lods := preload("res://addons/stbg_runtime/loader/instance_lods.gd")


func test_plan_keeps_at_most_four_levels_and_all_cast_shadows() -> void:
	var plan := Lods.plan(["a", "b", "c", "d", "e"], [30.0, 80.0, 200.0])
	check(plan["mesh_ids"] == ["a", "b", "c", "d"], "capped at four: %s" % [plan["mesh_ids"]])
	check(plan["switch_m"] == [30.0, 80.0, 200.0], "distances: %s" % [plan["switch_m"]])
	check(plan["shadow_lods"] == 4, "every level casts shadows")
	var single := Lods.plan(["a"], [])
	check(single["switch_m"].is_empty() and single["shadow_lods"] == 1, "one level")


func test_switch_distance_uses_the_manifest_then_defaults_in_ascending_order() -> void:
	check_near(Lods.switch_distance([25.0], 1), 25.0, "given")
	check_near(Lods.switch_distance([], 1), Lods.DEFAULT_STEP_M, "default first")
	check_near(Lods.switch_distance([], 3), Lods.DEFAULT_STEP_M * 3.0, "default third")
	check(Lods.switch_distance([100.0], 2) > 100.0, "stays above the level before")


func test_range_for_starts_where_the_last_level_ended() -> void:
	var plan := Lods.plan(["a", "b", "c"], [40.0, 90.0])
	check(Lods.range_for(plan, 0) == [0.0, 40.0], "first")
	check(Lods.range_for(plan, 1) == [40.0, 90.0], "middle")
	check(Lods.range_for(plan, 2) == [90.0, 0.0], "last has no end")


func test_to_transforms_reads_multimesh_order_and_adds_the_offset() -> void:
	# One instance: basis columns x (1,2,3), y (4,5,6), z (7,8,9), origin (10,11,12).
	var floats := PackedFloat32Array([1, 4, 7, 10, 2, 5, 8, 11, 3, 6, 9, 12])
	var result := Lods.to_transforms(floats, 1, Vector3(100, 0, -5))
	check(result.size() == 1, "one transform")
	check(result[0].basis.x == Vector3(1, 2, 3) and result[0].basis.z == Vector3(7, 8, 9), "basis")
	check(result[0].origin == Vector3(110, 11, 7), "origin shifted")
	check(Lods.to_transforms(floats, 0, Vector3.ZERO).is_empty(), "none")

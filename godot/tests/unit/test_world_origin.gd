## Unit tests for addons/stbg_runtime/loader/world_origin.gd.
extends "res://tests/unit_test.gd"

const WorldOrigin := preload("res://addons/stbg_runtime/loader/world_origin.gd")


func test_to_f64_converts_a_manifest_array() -> void:
	check(WorldOrigin.to_f64([1, 2.5, -3]) == PackedFloat64Array([1.0, 2.5, -3.0]), "values")


func test_to_local_subtracts_in_double_precision() -> void:
	# 20 km out, a 1 mm offset: float32 alone would round it away (spacing is ~2 mm there).
	var origin := WorldOrigin.at([20000.0, 0.0, -20000.0])
	var local: Vector3 = origin.to_local([20000.001, 5.0, -19990.0])
	check_near(local.x, 0.001, "x", 1e-6)
	check_near(local.y, 5.0, "y")
	check_near(local.z, 10.0, "z")


func test_at_defaults_to_the_world_origin_when_zero() -> void:
	check(WorldOrigin.at([0, 0, 0]).to_local([1, 2, 3]) == Vector3(1, 2, 3), "zero origin")

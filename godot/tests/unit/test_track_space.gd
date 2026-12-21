## Unit tests for addons/stbg_runtime/loader/track_space.gd (STBG-27).
extends "res://tests/unit_test.gd"

const Space := preload("res://addons/stbg_runtime/loader/track_space.gd")

## Road grid: 10 columns of 10 m along a 100 m lap, 4 rows of 5 m across from -10 m.
const GRID := {"columns": 10, "rows": 4, "along_spacing_m": 10.0, "across_min_m": -10.0, "across_spacing_m": 5.0}


## A sample at world (x, 0, z) heading `forward`, `distance` metres into the lap.
func _sample(distance: float, x: float, z: float, forward: Array) -> Dictionary:
	return {"distance_m": distance, "position": [x, 0.0, z], "forward": forward, "up": [0.0, 1.0, 0.0]}


## Samples around a circle of circumference 100 m centred on the origin, counter-clockwise
## seen from above (+X towards +Z), `count` of them, as a prepared line.
func _circle(closed: bool, count: int = 32) -> Dictionary:
	var radius := 100.0 / TAU
	var samples := []
	for i in range(count):
		var angle := TAU * i / count
		samples.append({"distance_m": 100.0 * i / count, "position": [radius * cos(angle), 0.0, radius * sin(angle)], "forward": [-sin(angle), 0.0, cos(angle)], "up": [0.0, 1.0, 0.0]})
	return Space.prepare(samples, func(position: Array) -> Vector3: return Vector3(position[0], position[1], position[2]), closed, 100.0)


## A straight line along +X from the origin, a sample every 25 m up to 75 m, 100 m long.
func _straight() -> Dictionary:
	var samples := []
	for i in range(4):
		samples.append(_sample(25.0 * i, 25.0 * i, 0.0, [1.0, 0.0, 0.0]))
	return Space.prepare(samples, func(position: Array) -> Vector3: return Vector3(position[0], position[1], position[2]), false, 100.0)


func test_prepare_files_every_sample_in_a_cell() -> void:
	var line := _straight()
	check(line["positions"].size() == 4 and line["distances"].size() == 4, "parallel arrays")
	check(line["cells"].has(Vector2i(0, 0)), "cell of the origin")
	check(line["cells"][Vector2i(1, 0)].size() == 1, "sample at 25 m filed in the next cell")
	check_near(line["forwards"][1].x, 1.0, "forward kept")


func test_project_gives_distance_along_and_right_of_the_line() -> void:
	var line := _straight()
	# Halfway between two samples and 2 m to the right: driving +X, right is +Z.
	var st := Space.project(line, Vector3(12.5, 0.0, 2.0))
	check_near(st.x, 12.5, "s")
	check_near(st.y, 2.0, "t right")
	# Left of the line is negative.
	check_near(Space.project(line, Vector3(37.5, 0.0, -3.0)).y, -3.0, "t left")


func test_project_on_a_curve_and_wrapping_a_closed_lap() -> void:
	var line := _circle(true)
	var radius := 100.0 / TAU
	# A quarter of the way round and 2 m inside the circle: the right-hand side here is inward.
	var inside := Vector3(0.0, 0.0, radius - 2.0)
	var st := Space.project(line, inside)
	check_near(st.x, 25.0, "s a quarter round, within chord error", 0.3)
	check_near(st.y, 2.0, "inside is to the right", 0.05)
	# Between the last sample and the start, s wraps and stays inside the lap.
	var angle := TAU * 31.5 / 32.0
	var wrapped := Space.project(line, Vector3(radius * cos(angle), 0.0, radius * sin(angle)))
	check(wrapped.x >= 0.0 and wrapped.x < 100.0, "s inside lap %f" % wrapped.x)
	check_near(wrapped.x, 98.4375, "s on the closing stretch", 0.1)


func test_a_point_to_point_line_does_not_wrap() -> void:
	var past_end := Space.project(_straight(), Vector3(90.0, 0.0, 1.0))
	check_near(past_end.x, 75.0, "stops at the last sample")


func test_project_with_nothing_in_reach_is_no_hit() -> void:
	var st := Space.project(_straight(), Vector3(5000.0, 0.0, 5000.0))
	check(is_nan(st.x) and is_nan(st.y), "no hit")


func test_texture_uv_maps_a_cell_to_its_texel_centre_and_clamps() -> void:
	# Cell (3, 1) sits at s = 30, t = -5; its texel centre is at (3.5 / 10, 1.5 / 4).
	var uv := Space.texture_uv(GRID, 30.0, -5.0)
	check_near(uv.x, 0.35, "u")
	check_near(uv.y, 0.375, "v")
	check(Space.texture_uv(GRID, -50.0, -90.0) == Vector2(0.0, 0.0), "clamped low")
	check(Space.texture_uv(GRID, 500.0, 90.0) == Vector2(1.0, 1.0), "clamped high")


func test_uv2_for_gives_one_coordinate_per_vertex() -> void:
	var line := _straight()
	var positions := PackedVector3Array([Vector3(10.0, 0.0, 0.0), Vector3(10.0, 0.0, 5.0), Vector3(9000.0, 0.0, 0.0)])
	# The mesh sits 5 m back of the scene's origin, so it is shifted +5 m on x.
	var uvs := Space.uv2_for(line, GRID, positions, Vector3(5.0, 0.0, 0.0))
	check(uvs.size() == 3, "one each")
	check(uvs[0].is_equal_approx(Space.texture_uv(GRID, 15.0, 0.0)), "on the line")
	check(uvs[1].is_equal_approx(Space.texture_uv(GRID, 15.0, 5.0)), "to the right")
	check(uvs[2] == Vector2.ZERO, "out of reach")

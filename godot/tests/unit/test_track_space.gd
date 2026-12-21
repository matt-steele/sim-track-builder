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
	var key := Space._cell_of(Vector3(25.0, 0.0, 0.0))
	check(key != Vector2i(0, 0) and line["cells"][key].size() == 1, "sample at 25 m filed in its own cell")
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


## A straight 100 m line along +X at height 0 with a second, 100 m long, deck over it at `deck_y`
## (crossing at right angles is not needed: the lookup only compares heights).
func _line_with_deck(deck_y: float) -> Dictionary:
	var samples := []
	for i in range(4):
		samples.append(_sample(25.0 * i, 25.0 * i, 0.0, [1.0, 0.0, 0.0]))
	# The deck runs along +Z at x = 50 and is 100 m further round the lap.
	for i in range(4):
		samples.append({"distance_m": 100.0 + 25.0 * i, "position": [50.0, deck_y, 25.0 * i - 40.0], "forward": [0.0, 0.0, 1.0], "up": [0.0, 1.0, 0.0]})
	return Space.prepare(samples, func(position: Array) -> Vector3: return Vector3(position[0], position[1], position[2]), false, 200.0)


func test_project_reads_the_road_at_the_points_own_height_at_a_crossover() -> void:
	var line := _line_with_deck(8.0)
	# On the lower road, 1 m from the deck's sample directly above: the lower road is the one read.
	var below := Space.project(line, Vector3(50.0, 0.0, 1.0))
	check_near(below.x, 50.0, "s on the lower road")
	# On the deck, at its own height: the deck.
	var above := Space.project(line, Vector3(50.0, 8.0, 5.0))
	check(above.x >= 100.0, "s on the deck %f" % above.x)


func test_project_falls_back_to_any_height_when_nothing_is_level() -> void:
	# A point 20 m above a lone road still reads it rather than missing.
	var st := Space.project(_straight(), Vector3(12.5, 20.0, 1.0))
	check_near(st.x, 12.5, "s from the road far below")


func test_texture_uv_leaves_the_lap_open_when_asked() -> void:
	check_near(Space.texture_uv(GRID, 104.0, 0.0, true).x, 1.09, "past the end is kept", 0.001)
	check(Space.texture_uv(GRID, 104.0, 0.0, false).x == 1.0, "clamped by default")


func test_a_closed_lap_keeps_the_end_of_the_lap_unclamped() -> void:
	var uvs := Space.uv2_for(_circle(true), GRID, PackedVector3Array([Vector3(100.0 / TAU, 0.0, 0.0)]), Vector3.ZERO)
	check_near(uvs[0].x, 0.05, "start of the lap", 0.005)


func test_split_seam_carries_a_triangle_across_the_start_line() -> void:
	# Corners at the lap's end (0.95), just past the start (0.05) and in between.
	var uv2 := PackedVector2Array([Vector2(0.95, 0.1), Vector2(0.99, 0.2), Vector2(0.05, 0.3), Vector2(0.5, 0.4)])
	var indices := PackedInt32Array([0, 1, 2, 0, 1, 3])
	var split := Space.split_seam(uv2, indices)
	# Only vertex 2 is low in the first triangle; the second triangle does not cross the line.
	check(split["copies"] == PackedInt32Array([2]), "one copy of vertex 2")
	check(split["uv2"].size() == 5 and split["uv2"][4].is_equal_approx(Vector2(1.05, 0.3)), "copy a lap on")
	check(split["indices"] == PackedInt32Array([0, 1, 4, 0, 1, 3]), "triangle uses the copy")


func test_split_seam_shares_a_copy_between_triangles_and_handles_unindexed_meshes() -> void:
	var uv2 := PackedVector2Array([Vector2(0.9, 0), Vector2(0.95, 0), Vector2(0.05, 0), Vector2(0.9, 1), Vector2(0.05, 1), Vector2(0.95, 1)])
	# Unindexed: triangles (0, 1, 2) and (3, 4, 5); vertices 2 and 4 are low, one copy each.
	var split := Space.split_seam(uv2, PackedInt32Array())
	check(split["copies"] == PackedInt32Array([2, 4]), "copies %s" % [split["copies"]])
	check(split["indices"] == PackedInt32Array([0, 1, 6, 3, 7, 5]), "indices %s" % [split["indices"]])
	# Two indexed triangles sharing the low vertex 2 share its one copy.
	var shared := Space.split_seam(uv2, PackedInt32Array([0, 1, 2, 1, 0, 2]))
	check(shared["copies"] == PackedInt32Array([2]), "one shared copy")


func test_split_seam_leaves_a_mesh_without_a_crossing_alone() -> void:
	var uv2 := PackedVector2Array([Vector2(0.1, 0), Vector2(0.2, 0), Vector2(0.3, 0)])
	var indices := PackedInt32Array([0, 1, 2])
	var split := Space.split_seam(uv2, indices)
	check(split["copies"].is_empty() and split["uv2"] == uv2 and split["indices"] == indices, "unchanged")


func test_ring_cells_walk_the_square_round_a_cell() -> void:
	check(Space._ring_cells(Vector2i(5, 5), 0) == [Vector2i(5, 5)], "ring 0 is the cell")
	var ring := Space._ring_cells(Vector2i(0, 0), 2)
	check(ring.size() == 16, "ring 2 has 16 cells")
	check(not ring.has(Vector2i(0, 0)) and not ring.has(Vector2i(1, 1)) and ring.has(Vector2i(-2, 2)) and ring.has(Vector2i(2, 0)), "only the outer square")


func test_a_far_sample_is_found_ring_by_ring() -> void:
	# 30 m from the only sample: four rings of 8 m cells out, still in reach.
	var line := Space.prepare([_sample(0.0, 0.0, 0.0, [1.0, 0.0, 0.0])], func(position: Array) -> Vector3: return Vector3(position[0], position[1], position[2]), false, 100.0)
	check(not is_nan(Space.project(line, Vector3(0.0, 0.0, 30.0)).x), "found at 30 m")
	check(is_nan(Space.project(line, Vector3(0.0, 0.0, 60.0)).x), "beyond the reach")

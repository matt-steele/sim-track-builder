## Unit tests for addons/stbg_runtime/loader/grass_field.gd.
extends "res://tests/unit_test.gd"

const Field := preload("res://addons/stbg_runtime/loader/grass_field.gd")


## A small ring for the tests: 2 m chunks, a 3 x 3 square, 4 blades a square metre.
func _ring(grid: int = 3) -> Dictionary:
	return {Field.KEY_NAME: "test", Field.KEY_CHUNK_M: 2.0, Field.KEY_GRID: grid, Field.KEY_PER_M2: 4.0, Field.KEY_FADE_BEGIN_M: 1.0, Field.KEY_FADE_END_M: 2.0, Field.KEY_WIDTH_M: 0.003}


func test_unit_is_repeatable_and_in_range() -> void:
	check(Field.unit(1, 2, 3) == Field.unit(1, 2, 3), "same inputs, same number")
	check(Field.unit(1, 2, 3) != Field.unit(1, 2, 4), "inputs matter")
	for i in range(50):
		var u := Field.unit(i, i * 7, 3)
		check(u >= 0.0 and u < 1.0, "in [0, 1)")


func test_ring_names_lists_the_rings_nearest_first() -> void:
	check(Field.ring_names() == [Field.RING_NEAR, Field.RING_MID, Field.RING_FAR], "names %s" % [Field.ring_names()])


func test_the_rings_fade_out_inside_their_squares() -> void:
	for ring in Field.RINGS:
		var reach := float(ring[Field.KEY_GRID]) * float(ring[Field.KEY_CHUNK_M]) * 0.5
		check(float(ring[Field.KEY_FADE_END_M]) <= reach, "%s ends inside its square" % ring[Field.KEY_NAME])
		check(ring[Field.KEY_FADE_BEGIN_M] < ring[Field.KEY_FADE_END_M], "fades over a distance")
		check(float(ring.get(Field.KEY_FADE_IN_END_M, 0.0)) <= float(ring[Field.KEY_FADE_BEGIN_M]), "%s grows in before it fades" % ring[Field.KEY_NAME])


func test_blades_per_chunk_is_density_times_area() -> void:
	check(Field.blades_per_chunk(_ring()) == 16, "4 a square metre over 4 square metres")


func test_layout_spreads_blades_over_the_chunk() -> void:
	var blades := Field.layout(_ring(), 7)
	check(blades.size() == 16 * Field.FLOATS_PER_BLADE, "every blade")
	check(blades == Field.layout(_ring(), 7), "same seed, same layout")
	check(blades != Field.layout(_ring(), 8), "seed matters")
	for i in range(16):
		var at := i * Field.FLOATS_PER_BLADE
		check(blades[at] >= 0.0 and blades[at] <= 2.0 and blades[at + 1] >= 0.0 and blades[at + 1] <= 2.0, "inside the chunk")
		check(blades[at + 4] >= Field.MIN_HEIGHT_SHARE and blades[at + 4] <= 1.0, "height share in range")
		check(blades[at + 3] < 1.0 and blades[at + 5] < 1.0, "draws in [0, 1)")


func test_chunk_corners_centre_an_odd_square_on_the_camera_chunk() -> void:
	var corners := Field.chunk_corners(_ring(), 3.1, -0.5)
	check(corners.size() == 9, "a corner per chunk")
	# The camera is in the chunk from (2, -2); one chunk each way round it.
	check(corners[0] == Vector2(0.0, -4.0) and corners[8] == Vector2(4.0, 0.0), "corners %s" % [corners])
	check(Field.chunk_corners(_ring(), 3.9, -0.1) == corners, "moving inside a chunk moves nothing")


func test_chunk_corners_centre_an_even_square_on_the_nearest_corner() -> void:
	var corners := Field.chunk_corners(_ring(2), 2.9, 1.2)
	check(corners == [Vector2(0.0, 0.0), Vector2(2.0, 0.0), Vector2(0.0, 2.0), Vector2(2.0, 2.0)], "corners %s" % [corners])


func test_height_range_is_the_lowest_and_highest() -> void:
	check(Field.height_range(PackedFloat32Array([3.0, -1.5, 8.0])) == Vector2(-1.5, 8.0), "range")
	check(Field.height_range(PackedFloat32Array()) == Vector2.ZERO, "empty")


func test_has_grass_needs_one_cell_with_some() -> void:
	check(not Field.has_grass(PackedByteArray([0, 0, 0])), "bare")
	check(Field.has_grass(PackedByteArray([0, 3, 0])), "one cell")

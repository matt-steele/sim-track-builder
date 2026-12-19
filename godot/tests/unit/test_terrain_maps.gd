## Unit tests for addons/stbg_runtime/loader/terrain_maps.gd.
extends "res://tests/unit_test.gd"

const Maps := preload("res://addons/stbg_runtime/loader/terrain_maps.gd")


func test_control_word_packs_the_fields() -> void:
	# Base 3, overlay 2, blend 0x80, hole: Terrain3D's bit layout.
	var word := Maps.control_word(3, 2, 0x80, true)
	check(word == (3 << 27) | (2 << 22) | (0x80 << 14) | (1 << 2), "word %x" % word)
	check(Maps.control_word(33, 0, 0, false) == (1 << 27), "slot masked to 5 bits")
	check(Maps.control_word(0, 0, 0, false) == 0, "zero")


func test_control_bytes_encodes_every_cell() -> void:
	var rgba := PackedByteArray([1, 0, 255, 255, 0, 1, 10, 255])
	var out := Maps.control_bytes(rgba, PackedByteArray([0, 255]), 2, 2)
	check(out.size() == 8, "size")
	check(out.decode_u32(0) == Maps.control_word(1, 0, 255, false), "cell 0")
	check(out.decode_u32(4) == Maps.control_word(0, 1, 10, true), "cell 1 hole")
	check(Maps.control_bytes(rgba, PackedByteArray(), 2, 2).size() == 8, "no hole map")


func test_control_bytes_refuses_bad_input() -> void:
	var rgba := PackedByteArray([1, 0, 255, 255])
	check(Maps.control_bytes(rgba, PackedByteArray(), 2, 2).is_empty(), "wrong cell count")
	check(Maps.control_bytes(rgba, PackedByteArray([0, 0]), 1, 2).is_empty(), "wrong hole size")
	check(Maps.control_bytes(rgba, PackedByteArray(), 1, 1).is_empty(), "slot beyond the list")


func test_height_problem_names_the_fault() -> void:
	check(Maps.height_problem(PackedFloat32Array([1, 2, 3, 4]), 2, 2) == "", "good")
	check(Maps.height_problem(PackedFloat32Array([1, 2, 3]), 2, 2).contains("3 samples"), "short")
	check(Maps.height_problem(PackedFloat32Array([1, NAN, 3, 4]), 2, 2).contains("finite"), "nan")
	check(Maps.height_problem(PackedFloat32Array([1, INF, 3, 4]), 2, 2).contains("finite"), "inf")


func test_hole_count_counts_non_zero_cells() -> void:
	check(Maps.hole_count(PackedByteArray()) == 0, "none")
	check(Maps.hole_count(PackedByteArray([0, 255, 1, 0])) == 2, "two")


func test_solid_faces_drops_squares_touching_a_hole() -> void:
	var heights := PackedFloat32Array([1, 2, 3, 4, 5, 6])
	# No holes: both squares of a 3 x 2 grid, two triangles each.
	check(Maps.solid_faces(heights, PackedByteArray([0, 0, 0, 0, 0, 0]), 3, 2, 2.0).size() == 12, "all solid")
	# A hole at the middle top sample touches both squares.
	check(Maps.solid_faces(heights, PackedByteArray([0, 1, 0, 0, 0, 0]), 3, 2, 2.0).is_empty(), "both dropped")
	# A hole at the far corner touches only the second square.
	var faces := Maps.solid_faces(heights, PackedByteArray([0, 0, 0, 0, 0, 1]), 3, 2, 2.0)
	check(faces.size() == 6, "one square left")
	check(faces[0] == Vector3(0.0, 1.0, 0.0) and faces[1] == Vector3(2.0, 2.0, 0.0), "first corner and the one beside it")
	# Godot's own convention: every triangle's plane normal points up.
	var all := Maps.solid_faces(heights, PackedByteArray([0, 0, 0, 0, 0, 0]), 3, 2, 2.0)
	for at in range(0, all.size(), 3):
		check(Plane(all[at], all[at + 1], all[at + 2]).normal.y > 0.0, "triangle %d faces up" % (at / 3))

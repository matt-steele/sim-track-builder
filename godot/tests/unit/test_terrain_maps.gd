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

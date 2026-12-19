## Unit tests for addons/stbg_runtime/loader/binary_buffers.gd.
extends "res://tests/unit_test.gd"

const Buffers := preload("res://addons/stbg_runtime/loader/binary_buffers.gd")
const Builder := preload("res://tests/runtime/stbg_fixture_builder.gd")


func test_decode_instances_reads_every_transform() -> void:
	var decoded := Buffers.decode_instances(Builder.instance_buffer(3), 3)
	check(decoded["count"] == 3, "count")
	check(decoded["transforms"].size() == 36, "floats %d" % decoded["transforms"].size())
	# The third instance sits at x = 2 (origin.x is the fourth float of its matrix).
	check_near(decoded["transforms"][2 * 12 + 3], 2.0, "origin x")


func test_decode_instances_refuses_bad_buffers() -> void:
	var good := Builder.instance_buffer(2)
	check(Buffers.decode_instances(good, 3).is_empty(), "wrong count")
	check(Buffers.decode_instances(good.slice(0, 20), 2).is_empty(), "truncated")
	check(Buffers.decode_instances(PackedByteArray(), 0).is_empty(), "empty")
	var wrong_magic := good.duplicate()
	wrong_magic[0] = 0x58
	check(Buffers.decode_instances(wrong_magic, 2).is_empty(), "magic")


func test_decode_road_grid_reads_heights_and_surfaces() -> void:
	var decoded := Buffers.decode_road_grid(Builder.road_buffer(4, 3), 4, 3)
	check(decoded["heights"].size() == 12 and decoded["surfaces"].size() == 12, "sizes")
	check(Buffers.decode_road_grid(Builder.road_buffer(4, 3), 3, 4).is_empty(), "swapped shape")
	check(Buffers.decode_road_grid(Builder.road_buffer(4, 3).slice(0, 40), 4, 3).is_empty(), "truncated")
	check(Buffers.decode_road_grid(Builder.instance_buffer(1), 1, 12).is_empty(), "wrong magic")

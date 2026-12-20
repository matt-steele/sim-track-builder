## Unit tests for addons/stbg_runtime/adapter/grass_field_node.gd.
extends "res://tests/unit_test.gd"

const FieldNode := preload("res://addons/stbg_runtime/adapter/grass_field_node.gd")


## Two chunks placed a camera's (x, z) floored to whole metres, then one metre on in x.
func _corners(x: float, z: float) -> Array[Vector2]:
	return [Vector2(floorf(x), floorf(z)), Vector2(floorf(x) + 1.0, floorf(z))]


## A field node with one ring of two chunks.
func _field() -> Node3D:
	var field := FieldNode.new()
	var chunks: Array[Node3D] = [Node3D.new(), Node3D.new()]
	for chunk in chunks:
		field.add_child(chunk)
	field.add_ring(chunks, _corners)
	return field


func test_add_ring_counts_rings() -> void:
	var field := _field()
	check(field.ring_count() == 1, "one ring")
	field.free()


func test_follow_places_chunks_and_skips_a_ring_that_has_not_moved() -> void:
	var field := _field()
	check(field.follow(Vector3(2.5, 9.0, -0.5)) == 1, "placed")
	check(field.get_child(0).position == Vector3(2.0, 0.0, -1.0) and field.get_child(1).position == Vector3(3.0, 0.0, -1.0), "at the corners")
	check(field.follow(Vector3(2.9, 1.0, -0.1)) == 0, "same square, nothing moves")
	check(field.follow(Vector3(4.1, 1.0, -0.1)) == 1, "a new square moves the ring")
	field.free()


func test_process_outside_a_tree_does_nothing() -> void:
	var field := _field()
	field._process(0.016)
	check(field.get_child(0).position == Vector3.ZERO, "no camera, no move")
	field.free()

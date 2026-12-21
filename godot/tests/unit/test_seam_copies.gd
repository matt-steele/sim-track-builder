## Unit tests for addons/stbg_runtime/adapter/seam_copies.gd (STBG-29).
extends "res://tests/unit_test.gd"

const Copies := preload("res://addons/stbg_runtime/adapter/seam_copies.gd")


func test_append_repeats_the_named_vertices_in_every_per_vertex_array() -> void:
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = PackedVector3Array([Vector3(0, 0, 0), Vector3(1, 0, 0), Vector3(2, 0, 0)])
	arrays[Mesh.ARRAY_NORMAL] = PackedVector3Array([Vector3.UP, Vector3.DOWN, Vector3.LEFT])
	arrays[Mesh.ARRAY_TEX_UV] = PackedVector2Array([Vector2(0, 0), Vector2(1, 0), Vector2(2, 0)])
	arrays[Mesh.ARRAY_TANGENT] = PackedFloat32Array([1, 0, 0, 1, 2, 0, 0, 1, 3, 0, 0, -1])
	arrays[Mesh.ARRAY_INDEX] = PackedInt32Array([0, 1, 2])
	var grown := Copies.append(arrays, PackedInt32Array([2, 0]), PackedInt32Array([0, 1, 3]))
	check(grown[Mesh.ARRAY_VERTEX] == PackedVector3Array([Vector3(0, 0, 0), Vector3(1, 0, 0), Vector3(2, 0, 0), Vector3(2, 0, 0), Vector3(0, 0, 0)]), "positions")
	check(grown[Mesh.ARRAY_NORMAL].size() == 5 and grown[Mesh.ARRAY_NORMAL][3] == Vector3.LEFT, "normals")
	check(grown[Mesh.ARRAY_TEX_UV][4] == Vector2(0, 0), "uvs")
	check(grown[Mesh.ARRAY_TANGENT].size() == 20 and grown[Mesh.ARRAY_TANGENT][12] == 3.0 and grown[Mesh.ARRAY_TANGENT][15] == -1.0 and grown[Mesh.ARRAY_TANGENT][16] == 1.0, "tangents keep their four floats")
	check(grown[Mesh.ARRAY_INDEX] == PackedInt32Array([0, 1, 3]), "new triangle list")
	check(grown[Mesh.ARRAY_COLOR] == null, "absent arrays stay absent")
	check(arrays[Mesh.ARRAY_VERTEX].size() == 3, "input untouched")

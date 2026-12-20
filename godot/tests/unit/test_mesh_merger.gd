## Unit tests for addons/stbg_runtime/features/mesh_merger.gd.
extends "res://tests/unit_test.gd"

const Merger := preload("res://addons/stbg_runtime/features/mesh_merger.gd")


## A one-triangle mesh instance with an optional normal array.
func _instance(with_normals: bool) -> MeshInstance3D:
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = PackedVector3Array([Vector3.ZERO, Vector3.RIGHT, Vector3.BACK])
	if with_normals:
		arrays[Mesh.ARRAY_NORMAL] = PackedVector3Array([Vector3.UP, Vector3.UP, Vector3.UP])
	arrays[Mesh.ARRAY_INDEX] = PackedInt32Array([0, 1, 2])
	var mesh := ArrayMesh.new()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	var instance := MeshInstance3D.new()
	instance.mesh = mesh
	return instance


## A manifest-like entry.
func _entry(id: String) -> Dictionary:
	return {"id": id, "render": true, "collision": false, "lod_group": null, "materials": {}}


func test_is_mergeable_accepts_only_static_horizon_entries() -> void:
	check(Merger.is_mergeable(_entry("polish_horizon_t3")), "horizon merges")
	check(not Merger.is_mergeable(_entry("road_x0")), "road does not")
	var lod := _entry("polish_horizon_a")
	lod["lod_group"] = "g"
	check(not Merger.is_mergeable(lod), "lod does not")
	var hidden := _entry("polish_horizon_b")
	hidden["collision"] = true
	check(not Merger.is_mergeable(hidden), "collision does not")


func test_add_and_flush_make_one_mesh_per_cell() -> void:
	var merger := Merger.new()
	var chunk := Node3D.new()
	var a := _instance(true)
	var b := _instance(false)
	var far := _instance(true)
	merger.add(_entry("polish_horizon_a"), Vector3(10, 0, 0), [a], chunk, {})
	merger.add(_entry("polish_horizon_b"), Vector3(20, 0, 0), [b], chunk, {})
	merger.add(_entry("polish_horizon_c"), Vector3(9000, 0, 0), [far], chunk, {})
	check(merger._buckets.size() == 2, "two cells")
	var surface: Dictionary = merger._buckets["0_0"]["surfaces"][""]
	check(surface["arrays"][Mesh.ARRAY_VERTEX].size() == 6, "two triangles merged")
	check(surface["arrays"][Mesh.ARRAY_INDEX][3] == 3, "indices rebased")
	check(surface["arrays"][Mesh.ARRAY_NORMAL].size() == 6, "missing normals filled")
	check(merger.flush() == 2, "two cells make two meshes")
	check(chunk.get_child_count() == 2, "one node per cell")
	for node: Node in [chunk, a, b, far]:
		node.free()


func test_flush_with_nothing_makes_nothing() -> void:
	check(Merger.new().flush() == 0, "empty")

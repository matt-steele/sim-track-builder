## Unit tests for ui/preview3d/mesh_builder.gd.
extends "res://tests/unit_test.gd"

const MeshBuilder := preload("res://ui/preview3d/mesh_builder.gd")


## One triangle in the dictionary shape TerrainPreview returns.
func _triangle() -> Dictionary:
	return {
		"positions": PackedVector3Array([Vector3.ZERO, Vector3.RIGHT, Vector3.BACK]),
		"normals": PackedVector3Array([Vector3.UP, Vector3.UP, Vector3.UP]),
		"uvs": PackedVector2Array([Vector2.ZERO, Vector2.RIGHT, Vector2.DOWN]),
		"indices": PackedInt32Array([0, 1, 2]),
	}


func test_array_mesh_builds_one_surface() -> void:
	var mesh := MeshBuilder.array_mesh(_triangle())
	check(mesh != null and mesh.get_surface_count() == 1, "no surface")
	check(mesh.surface_get_array_len(0) == 3, "vertex count")
	check(mesh.surface_get_array_index_len(0) == 3, "index count")


func test_array_mesh_is_null_without_triangles() -> void:
	check(MeshBuilder.array_mesh({}) == null, "empty dictionary")
	var d := _triangle()
	d["indices"] = PackedInt32Array()
	check(MeshBuilder.array_mesh(d) == null, "no indices")


func test_material_lit_or_unshaded() -> void:
	var lit := MeshBuilder.material(Color.RED)
	check(lit.albedo_color == Color.RED and lit.shading_mode == BaseMaterial3D.SHADING_MODE_PER_PIXEL, "lit")
	var flat := MeshBuilder.material(Color.BLUE, true)
	check(flat.shading_mode == BaseMaterial3D.SHADING_MODE_UNSHADED and flat.no_depth_test, "unshaded")

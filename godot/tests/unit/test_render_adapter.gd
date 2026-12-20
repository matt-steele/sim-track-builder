## Unit tests for addons/stbg_runtime/adapter/render_adapter.gd.
extends "res://tests/unit_test.gd"

const Render := preload("res://addons/stbg_runtime/adapter/render_adapter.gd")
## A box has 12 triangles; a plane of one quad has 2.
const BOX_TRIANGLES := 12


func test_mesh_triangles_counts_a_primitive_mesh() -> void:
	check(Render.mesh_triangles(BoxMesh.new()) == BOX_TRIANGLES, "box")


func test_mesh_triangles_of_null_is_zero() -> void:
	check(Render.mesh_triangles(null) == 0, "null")


func test_mesh_triangles_skips_line_surfaces() -> void:
	var mesh := ArrayMesh.new()
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = PackedVector3Array([Vector3.ZERO, Vector3.RIGHT, Vector3.UP])
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_LINES, arrays)
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	check(Render.mesh_triangles(mesh) == 1, "only the triangle surface")


func test_frame_render_info_has_both_counts() -> void:
	var info := Render.frame_render_info(tree.root)
	check(info.has("draw_calls") and info.has("triangles"), "keys")

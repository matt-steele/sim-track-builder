## Unit tests for addons/stbg_runtime/features/road_uv2.gd (STBG-27).
extends "res://tests/unit_test.gd"

const Feature := preload("res://addons/stbg_runtime/features/road_uv2.gd")
const Origin := preload("res://addons/stbg_runtime/loader/world_origin.gd")


## A manifest with a straight 100 m closed-lap racing line along +X and a road grid for it.
func _manifest() -> Dictionary:
	var samples := []
	for i in range(4):
		samples.append({"distance_m": 25.0 * i, "position": [25.0 * i, 0.0, 0.0], "forward": [1.0, 0.0, 0.0], "up": [0.0, 1.0, 0.0]})
	return {
		"track": {"closed": false, "length_m": 100.0},
		"racing_line": {"spacing_m": 25.0, "samples": samples},
		"road_surface": {"columns": 10, "rows": 4, "along_spacing_m": 10.0, "across_min_m": -10.0, "across_spacing_m": 5.0},
	}


func test_prepare_measures_from_the_racing_line_and_grid() -> void:
	var prepared := Feature.prepare(_manifest(), Origin.at([0.0, 0.0, 0.0]))
	check(prepared["line"]["positions"].size() == 4, "line prepared")
	check(prepared["grid"]["columns"] == 10, "grid kept")
	# The scene's origin moves with the world origin the track is loaded at.
	var moved := Feature.prepare(_manifest(), Origin.at([10.0, 0.0, 0.0]))
	check_near(moved["line"]["positions"][0].x, -10.0, "positions relative to the origin")


func test_prepare_is_empty_without_a_road_grid_or_line() -> void:
	var manifest := _manifest()
	manifest.erase("road_surface")
	check(Feature.prepare(manifest, Origin.at([0.0, 0.0, 0.0])).is_empty(), "no grid")
	manifest = _manifest()
	manifest["racing_line"]["samples"] = []
	check(Feature.prepare(manifest, Origin.at([0.0, 0.0, 0.0])).is_empty(), "no line")


func test_wants_only_road_meshes_with_something_to_measure_from() -> void:
	var prepared := Feature.prepare(_manifest(), Origin.at([0.0, 0.0, 0.0]))
	check(Feature.wants({"role": "road"}, prepared), "road")
	check(not Feature.wants({"role": "kerb"}, prepared), "kerb")
	check(not Feature.wants({"role": "road"}, {}), "nothing to measure from")
	check(not Feature.wants({}, prepared), "no role")


## A mesh instance of one flat quad over x 0 to 20 and z 0 to 4.
func _quad_instance() -> MeshInstance3D:
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = PackedVector3Array([Vector3(0, 0, 0), Vector3(20, 0, 0), Vector3(20, 0, 4), Vector3(0, 0, 4)])
	arrays[Mesh.ARRAY_INDEX] = PackedInt32Array([0, 1, 2, 0, 2, 3])
	var mesh := ArrayMesh.new()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	var instance := MeshInstance3D.new()
	instance.mesh = mesh
	return instance


func test_apply_writes_track_space_uv2_where_the_renderer_keeps_geometry() -> void:
	var prepared := Feature.prepare(_manifest(), Origin.at([0.0, 0.0, 0.0]))
	var instance := _quad_instance()
	var done := Feature.apply([instance] as Array[MeshInstance3D], prepared, Vector3.ZERO)
	var arrays := instance.mesh.surface_get_arrays(0)
	if arrays.is_empty():
		# The headless renderer keeps no geometry, so nothing can be written (the visual job checks the picture).
		check(done == 0, "nothing written headless")
	else:
		check(done == 1, "one surface")
		var uv2: PackedVector2Array = arrays[Mesh.ARRAY_TEX_UV2]
		# Vertex (20, 0, 4): s = 20 m, t = 4 m right of the line, so u = 2.5 / 10 and v = (14 / 5 + 0.5) / 4.
		check(uv2.size() == 4 and uv2[2].is_equal_approx(Vector2(0.25, 0.825)), "uv2 %s" % [uv2])
	instance.free()

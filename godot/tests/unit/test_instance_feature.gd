## Unit tests for addons/stbg_runtime/features/instance_feature.gd.
extends "res://tests/unit_test.gd"

const Feature := preload("res://addons/stbg_runtime/features/instance_feature.gd")
const Builder := preload("res://tests/runtime/stbg_fixture_builder.gd")

const SCRATCH := "user://stbg_instances_test"


## The richer fixture on disk and a chunk node map.
func _setup() -> Dictionary:
	var path := Builder.docs_root().path_join("0.2.0").path_join(Builder.EXAMPLE_FILE)
	var manifest := Builder.with_instances(JSON.parse_string(FileAccess.get_file_as_string(path)))
	Builder.write_package(manifest, SCRATCH)
	return {"manifest": manifest, "chunks": {"x0_z0": Node3D.new()}}


func test_add_all_draws_each_set_with_a_multimesh() -> void:
	var setup := _setup()
	var errors: Array[String] = []
	var drawn := Feature.add_all(setup["manifest"], SCRATCH, setup["chunks"], errors)
	check(errors.is_empty() and drawn == 3, "drawn %d errors %s" % [drawn, errors])
	var node: MultiMeshInstance3D = setup["chunks"]["x0_z0"].get_node("rock")
	check(node.multimesh.instance_count == 3, "instance count")
	setup["chunks"]["x0_z0"].free()
	Builder.remove_tree(SCRATCH)


func test_a_bad_buffer_or_missing_mesh_is_reported() -> void:
	var setup := _setup()
	var errors: Array[String] = []
	DirAccess.remove_absolute(SCRATCH.path_join("instances/rock_x0_z0.bin"))
	check(Feature.add_all(setup["manifest"], SCRATCH, setup["chunks"], errors) == 0 and errors.size() == 1, "bad buffer %s" % [errors])
	Builder._write_bytes(SCRATCH.path_join("instances/rock_x0_z0.bin"), Builder.instance_buffer(3))
	DirAccess.remove_absolute(SCRATCH.path_join("meshes/road_x0_z0.glb"))
	errors.clear()
	check(Feature.add_all(setup["manifest"], SCRATCH, setup["chunks"], errors) == 0 and errors.size() >= 1, "missing mesh %s" % [errors])
	setup["chunks"]["x0_z0"].free()
	Builder.remove_tree(SCRATCH)


func test_names_leaving_the_package_are_refused() -> void:
	var setup := _setup()
	var errors: Array[String] = []
	setup["manifest"]["instances"][0]["file"] = "/etc/passwd"
	check(Feature.add_all(setup["manifest"], SCRATCH, setup["chunks"], errors) == 0 and errors.size() == 1, "buffer name %s" % [errors])
	setup["manifest"]["instances"][0]["file"] = "instances/rock_x0_z0.bin"
	setup["manifest"]["meshes"][0]["file"] = "../x.glb"
	errors.clear()
	check(Feature.add_all(setup["manifest"], SCRATCH, setup["chunks"], errors) == 0 and errors.size() == 1, "mesh name %s" % [errors])
	setup["chunks"]["x0_z0"].free()
	Builder.remove_tree(SCRATCH)

## Unit tests for addons/stbg_runtime/features/mesh_feature.gd.
extends "res://tests/unit_test.gd"

const Feature := preload("res://addons/stbg_runtime/features/mesh_feature.gd")
const Library := preload("res://addons/stbg_runtime/features/material_library.gd")
const Builder := preload("res://tests/runtime/stbg_fixture_builder.gd")

const SCRATCH := "user://stbg_meshes_test"


## The richer fixture written to SCRATCH, with its chunk nodes and materials.
func _setup() -> Dictionary:
	var path := Builder.docs_root().path_join("0.2.0").path_join(Builder.EXAMPLE_FILE)
	var manifest := Builder.with_instances(JSON.parse_string(FileAccess.get_file_as_string(path)))
	Builder.write_package(manifest, SCRATCH)
	var chunks := {}
	for chunk: Dictionary in manifest["chunks"]:
		var node := Node3D.new()
		chunks[chunk["id"]] = node
	var errors: Array[String] = []
	return {"manifest": manifest, "chunks": chunks, "errors": errors, "materials": Library.build(manifest, SCRATCH, errors)}


## Frees the chunk nodes of a setup.
func _teardown(setup: Dictionary) -> void:
	for node: Node in setup["chunks"].values():
		node.free()
	Builder.remove_tree(SCRATCH)


func test_add_all_places_meshes_collision_and_lod_ranges() -> void:
	var setup := _setup()
	var counts := Feature.add_all(setup["manifest"], SCRATCH, setup["chunks"], setup["materials"], setup["errors"])
	check(setup["errors"].is_empty(), "errors %s" % [setup["errors"]])
	check(counts == {"meshes": 2, "bodies": 1}, "counts %s" % [counts])
	var chunk: Node3D = setup["chunks"]["x0_z0"]
	var lod0: MeshInstance3D = chunk.get_node("road_x0_z0").get_child(0)
	var lod1: MeshInstance3D = chunk.get_node("road_x0_z0_lod1").get_child(0)
	check_near(lod0.visibility_range_end, 50.0, "lod0 end")
	check_near(lod1.visibility_range_begin, 50.0, "lod1 begin")
	check_near(lod1.visibility_range_end, 0.0, "lod1 has no end")
	check(lod0.get_surface_override_material(0) != null, "material applied")
	check(chunk.has_node("road_x0_z0_collision"), "collision body")
	_teardown(setup)


func test_a_missing_mesh_is_reported_and_the_rest_still_load() -> void:
	var setup := _setup()
	DirAccess.remove_absolute(SCRATCH.path_join("meshes/road_x0_z0.glb"))
	var counts := Feature.add_all(setup["manifest"], SCRATCH, setup["chunks"], setup["materials"], setup["errors"])
	check(setup["errors"].size() == 1 and counts["meshes"] == 1, "errors %s counts %s" % [setup["errors"], counts])
	_teardown(setup)


func test_a_collision_only_mesh_draws_nothing() -> void:
	var setup := _setup()
	setup["manifest"]["meshes"][0]["render"] = false
	var counts := Feature.add_all(setup["manifest"], SCRATCH, setup["chunks"], setup["materials"], setup["errors"])
	check(counts == {"meshes": 1, "bodies": 1}, "counts %s" % [counts])
	check(not setup["chunks"]["x0_z0"].has_node("road_x0_z0"), "no visual holder")
	_teardown(setup)


func test_load_first_mesh_and_first_mesh() -> void:
	var errors: Array[String] = []
	Builder._write_glb(SCRATCH.path_join("m.glb"), ["m"])
	check(Feature.load_first_mesh(SCRATCH.path_join("m.glb"), errors) != null, "mesh %s" % [errors])
	check(Feature.load_first_mesh(SCRATCH.path_join("none.glb"), errors) == null, "missing")
	var node := Node3D.new()
	check(Feature.first_mesh(node) == null, "empty tree")
	var instance := MeshInstance3D.new()
	instance.mesh = BoxMesh.new()
	node.add_child(instance)
	check(Feature.first_mesh(node) == instance.mesh, "found in child")
	node.free()
	Builder.remove_tree(SCRATCH)


func test_a_name_leaving_the_package_is_refused() -> void:
	var setup := _setup()
	setup["manifest"]["meshes"][0]["file"] = "../../outside.glb"
	var counts := Feature.add_all(setup["manifest"], SCRATCH, setup["chunks"], setup["materials"], setup["errors"])
	check(setup["errors"].size() == 1 and counts["meshes"] == 1, "errors %s" % [setup["errors"]])
	_teardown(setup)

## Unit tests for addons/stbg_runtime/features/instance_feature.gd.
extends "res://tests/unit_test.gd"

const Feature := preload("res://addons/stbg_runtime/features/instance_feature.gd")
const Builder := preload("res://tests/runtime/stbg_fixture_builder.gd")

const SCRATCH := "user://stbg_instances_test"


## The richer fixture on disk and a chunk node map.
func _setup() -> Dictionary:
	var path := Builder.docs_root().path_join("0.3.0").path_join(Builder.EXAMPLE_FILE)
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
	# The fixture set has two levels: the best ends where the second begins; its rock is small, so neither casts shadows.
	var lower: MultiMeshInstance3D = setup["chunks"]["x0_z0"].get_node("rock_lod1")
	check_near(node.visibility_range_end, 50.0, "best ends at the group distance")
	check_near(lower.visibility_range_begin, 50.0, "lower begins there")
	check(lower.cast_shadow == GeometryInstance3D.SHADOW_CASTING_SETTING_OFF, "a small plant casts no shadow")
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


func test_terrain3d_is_not_used_without_the_extension() -> void:
	# Without the class the adapter declines and the set falls back to multimesh nodes.
	var setup := _setup()
	var errors: Array[String] = []
	var terrain := Node3D.new()
	var drawn := Feature.add_all(setup["manifest"], SCRATCH, setup["chunks"], errors, terrain)
	check(drawn == 3 and setup["chunks"]["x0_z0"].has_node("rock"), "fell back: %d %s" % [drawn, errors])
	terrain.free()
	setup["chunks"]["x0_z0"].free()
	Builder.remove_tree(SCRATCH)


func test_far_cull_distance_ends_the_last_level() -> void:
	var setup := _setup()
	setup["manifest"]["lighting"]["post"] = {"instance_cull_m": 250.0}
	var errors: Array[String] = []
	Feature.add_all(setup["manifest"], SCRATCH, setup["chunks"], errors)
	var lower: MultiMeshInstance3D = setup["chunks"]["x0_z0"].get_node("rock_lod1")
	check(is_equal_approx(lower.visibility_range_end, Feature.MIN_CULL_M), "a near cull is held back to the minimum")
	setup["chunks"]["x0_z0"].free()


func test_apply_materials_puts_the_named_material_on_each_surface() -> void:
	var mesh := BoxMesh.new()
	var source := StandardMaterial3D.new()
	source.resource_name = "scatter_tree"
	mesh.material = source
	var built := StandardMaterial3D.new()
	Feature.apply_materials(mesh, {"scatter_tree": "trees"}, {"trees": built})
	check(mesh.surface_get_material(0) == built, "built material applied")
	Feature.apply_materials(mesh, {"scatter_tree": "missing"}, {"trees": StandardMaterial3D.new()})
	check(mesh.surface_get_material(0) == built, "unknown id keeps the material")


func test_casts_shadow_only_for_tall_meshes() -> void:
	var tall := BoxMesh.new()
	tall.size = Vector3(1, Feature.SHADOW_MIN_HEIGHT_M, 1)
	var small := BoxMesh.new()
	small.size = Vector3(1, Feature.SHADOW_MIN_HEIGHT_M * 0.5, 1)
	check(Feature.casts_shadow(tall), "a tall mesh casts shadows")
	check(not Feature.casts_shadow(small), "a small plant does not")


func test_far_cull_keeps_never_and_holds_the_minimum() -> void:
	check(is_equal_approx(Feature.far_cull(0.0), 0.0), "never stays never")
	check(is_equal_approx(Feature.far_cull(180.0), Feature.MIN_CULL_M), "too near is held back")
	check(is_equal_approx(Feature.far_cull(900.0), 900.0), "far enough is kept")

## Unit tests for addons/stbg_runtime/features/grass_feature.gd.
extends "res://tests/unit_test.gd"

const Feature := preload("res://addons/stbg_runtime/features/grass_feature.gd")
const WorldOrigin := preload("res://addons/stbg_runtime/loader/world_origin.gd")
const Builder := preload("res://tests/runtime/stbg_fixture_builder.gd")
const GrassField := preload("res://addons/stbg_runtime/loader/grass_field.gd")

const SCRATCH := "user://stbg_grass_test"


## The grass fixture's manifest, written to disk.
func _manifest() -> Dictionary:
	var path := Builder.docs_root().path_join("0.3.0").path_join(Builder.EXAMPLE_FILE)
	var manifest := Builder.with_grass(JSON.parse_string(FileAccess.get_file_as_string(path)))
	Builder.write_package(manifest, SCRATCH)
	return manifest


func test_add_builds_the_rings_round_the_camera() -> void:
	var root := Node3D.new()
	var errors: Array[String] = []
	var result := Feature.add(_manifest(), SCRATCH, root, WorldOrigin.at([0, 0, 0]), errors)
	check(errors.is_empty(), "errors %s" % [errors])
	check(result["tiers"].keys() == ["near", "mid", "far"], "rings %s" % [result["tiers"]])
	check(result["tiers"]["near"] > result["tiers"]["mid"] and result["tiers"]["mid"] > 0 and result["tiers"]["far"] > 0, "counts %s" % [result["tiers"]])
	check(result["instances"] == result["tiers"]["near"] + result["tiers"]["mid"] + result["tiers"]["far"], "total")
	var grass: Node3D = root.get_node(Feature.GRASS_NODE_NAME)
	var chunks := 0
	for ring in GrassField.RINGS:
		chunks += int(ring[GrassField.KEY_GRID]) * int(ring[GrassField.KEY_GRID])
	check(grass.get_child_count() == chunks and grass.ring_count() == GrassField.RINGS.size(), "a node per chunk, every ring")
	var near := grass.get_child(0) as MeshInstance3D
	check(near.mesh != null and near.material_override.get_shader_parameter("field_map") != null, "mesh and maps")
	# Following a camera puts the near square round it.
	grass.follow(Vector3(1.0, 0.0, 1.0))
	var corner: Vector2 = GrassField.chunk_corners(GrassField.RINGS[0], 1.0, 1.0)[0]
	check(near.position == Vector3(corner.x, 0.0, corner.y), "the near square's first chunk")
	root.free()
	Builder.remove_tree(SCRATCH)


func test_add_puts_the_grass_look_on_every_ring() -> void:
	var manifest := _manifest()
	manifest["vegetation"]["grass"][Feature.KEY_LOOK] = {"clump_m": 0.6, "blade_gain": [1.5, 1.2, 0.6]}
	var root := Node3D.new()
	var errors: Array[String] = []
	Feature.add(manifest, SCRATCH, root, WorldOrigin.at([0, 0, 0]), errors)
	var grass: Node3D = root.get_node(Feature.GRASS_NODE_NAME)
	var last := grass.get_child(grass.get_child_count() - 1) as MeshInstance3D
	check(is_equal_approx(last.material_override.get_shader_parameter("clump_m"), 0.6), "tufts on the far ring")
	check(last.material_override.get_shader_parameter("blade_gain") == Vector3(1.5, 1.2, 0.6), "straw gain")
	root.free()
	Builder.remove_tree(SCRATCH)


func test_add_leaves_out_the_rings_where_nothing_grows() -> void:
	var manifest := _manifest()
	var density := Image.create(4, 3, false, Image.FORMAT_R8)
	density.save_png(SCRATCH.path_join(manifest["vegetation"]["grass"]["density_map"]))
	var root := Node3D.new()
	var errors: Array[String] = []
	var result := Feature.add(manifest, SCRATCH, root, WorldOrigin.at([0, 0, 0]), errors)
	check(result["instances"] == 0 and root.get_node(Feature.GRASS_NODE_NAME).get_child_count() == 0, "bare")
	root.free()
	Builder.remove_tree(SCRATCH)


func test_add_without_grass_does_nothing() -> void:
	var root := Node3D.new()
	var errors: Array[String] = []
	check(Feature.add({"vegetation": {"grass": null}}, SCRATCH, root, WorldOrigin.at([0, 0, 0]), errors)["instances"] == 0, "null grass")
	check(Feature.add({}, SCRATCH, root, WorldOrigin.at([0, 0, 0]), errors)["tiers"].is_empty(), "no vegetation")
	check(root.get_child_count() == 0 and errors.is_empty(), "nothing added")
	root.free()


func test_add_needs_the_terrain_grid() -> void:
	var manifest := _manifest()
	manifest["terrain"] = null
	var root := Node3D.new()
	var errors: Array[String] = []
	check(Feature.add(manifest, SCRATCH, root, WorldOrigin.at([0, 0, 0]), errors)["instances"] == 0, "refused")
	check(errors.size() == 1 and root.get_child_count() == 0, "named once")
	root.free()
	Builder.remove_tree(SCRATCH)


func test_add_reports_missing_and_mismatched_maps() -> void:
	var manifest := _manifest()
	var root := Node3D.new()
	var errors: Array[String] = []
	DirAccess.remove_absolute(SCRATCH.path_join(manifest["vegetation"]["grass"]["color_map"]))
	check(Feature.add(manifest, SCRATCH, root, WorldOrigin.at([0, 0, 0]), errors)["instances"] == 0, "missing map")
	check(not errors.is_empty(), "missing named")
	errors.clear()
	manifest["terrain"]["size"] = [5, 3]
	Feature.add(manifest, SCRATCH, root, WorldOrigin.at([0, 0, 0]), errors)
	check(not errors.is_empty(), "size mismatch named")
	root.free()
	Builder.remove_tree(SCRATCH)


func test_add_with_a_grass_block_missing_its_maps_does_nothing_quietly() -> void:
	var manifest := _manifest()
	manifest["vegetation"]["grass"].erase("density_map")
	var root := Node3D.new()
	var errors: Array[String] = []
	check(Feature.add(manifest, SCRATCH, root, WorldOrigin.at([0, 0, 0]), errors)["instances"] == 0, "no instances")
	check(errors.is_empty() and root.get_child_count() == 0, "no errors, nothing added")
	root.free()

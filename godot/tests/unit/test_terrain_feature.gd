## Unit tests for addons/stbg_runtime/features/terrain_feature.gd and the adapter's terrain calls.
extends "res://tests/unit_test.gd"

const Feature := preload("res://addons/stbg_runtime/features/terrain_feature.gd")
const Adapter := preload("res://addons/stbg_runtime/adapter/engine_adapter.gd")
const WorldOrigin := preload("res://addons/stbg_runtime/loader/world_origin.gd")
const Builder := preload("res://tests/runtime/stbg_fixture_builder.gd")

const SCRATCH := "user://stbg_terrain_test"


## The terrain fixture's manifest, written to disk.
func _manifest() -> Dictionary:
	var path := Builder.docs_root().path_join("0.3.0").path_join(Builder.EXAMPLE_FILE)
	var manifest := Builder.with_terrain(JSON.parse_string(FileAccess.get_file_as_string(path)))
	Builder.write_package(manifest, SCRATCH)
	return manifest


func test_add_builds_the_terrain_and_places_it() -> void:
	var root := Node3D.new()
	var errors: Array[String] = []
	var result := Feature.add(_manifest(), SCRATCH, root, WorldOrigin.at([10.0, 5.0, 20.0]), errors)
	check(errors.is_empty(), "errors %s" % [errors])
	check(result["samples"] == 12, "samples")
	var expected := Feature.MODE_TERRAIN3D if Adapter.has_terrain3d() else Feature.MODE_HEIGHTMAP
	check(result["mode"] == expected, "mode %s" % result["mode"])
	var node: Node3D = root.get_node("Terrain")
	# Only the fallback body is moved; Terrain3D is placed by its import and stays at zero.
	var want := Vector3.ZERO if result["mode"] == Feature.MODE_TERRAIN3D else Vector3(-10.0, 0.0, -20.0)
	check(node.position.is_equal_approx(want), "placed at %s" % node.position)
	root.free()
	Builder.remove_tree(SCRATCH)


func test_add_without_terrain_does_nothing() -> void:
	var root := Node3D.new()
	var errors: Array[String] = []
	var manifest := {"terrain": null}
	check(Feature.add(manifest, SCRATCH, root, WorldOrigin.at([0, 0, 0]), errors)["mode"] == Feature.MODE_NONE, "mode")
	check(root.get_child_count() == 0 and errors.is_empty(), "nothing added")
	root.free()


func test_add_reports_missing_and_mismatched_files() -> void:
	var manifest := _manifest()
	var root := Node3D.new()
	var errors: Array[String] = []
	manifest["terrain"]["size"] = [5, 3]
	check(Feature.add(manifest, SCRATCH, root, WorldOrigin.at([0, 0, 0]), errors)["mode"] == Feature.MODE_NONE, "size mismatch refused")
	check(not errors.is_empty() and root.get_child_count() == 0, "reported")
	manifest["terrain"]["size"] = [4, 3]
	manifest["terrain"]["height"] = "maps/missing.exr"
	errors.clear()
	Feature.add(manifest, SCRATCH, root, WorldOrigin.at([0, 0, 0]), errors)
	check(errors.any(func(e: String) -> bool: return e.contains("not found")), "missing file named")
	manifest["terrain"]["height"] = "../escape.exr"
	errors.clear()
	Feature.add(manifest, SCRATCH, root, WorldOrigin.at([0, 0, 0]), errors)
	check(not errors.is_empty(), "path guard")
	root.free()
	Builder.remove_tree(SCRATCH)


func test_add_refuses_a_slot_the_manifest_does_not_list() -> void:
	var manifest := _manifest()
	manifest["terrain"]["materials"] = ["terrain"]
	var errors: Array[String] = []
	var root := Node3D.new()
	Feature.add(manifest, SCRATCH, root, WorldOrigin.at([0, 0, 0]), errors)
	check(errors.any(func(e: String) -> bool: return e.contains("slot")), "slot named %s" % [errors])
	root.free()
	Builder.remove_tree(SCRATCH)


func test_heightmap_body_matches_the_samples() -> void:
	var body := Adapter.make_heightmap_body(PackedFloat32Array([1, 2, 3, 4, 5, 6]), 3, 2, 2.0)
	var shape_node := body.get_child(0) as CollisionShape3D
	var shape := shape_node.shape as HeightMapShape3D
	check(shape.map_width == 3 and shape.map_depth == 2, "grid")
	check(shape_node.position.is_equal_approx(Vector3(2.0, 0.0, 1.0)), "first sample at the origin")
	check(shape_node.scale.is_equal_approx(Vector3(2.0, 1.0, 2.0)), "cell scale")
	body.free()


func test_adapter_image_readers_convert_formats() -> void:
	var floats := Image.create_from_data(2, 1, false, Image.FORMAT_RF, PackedFloat32Array([3.5, 4.5]).to_byte_array())
	check(Adapter.image_floats(floats) == PackedFloat32Array([3.5, 4.5]), "floats")
	var rgb := Image.create(1, 1, false, Image.FORMAT_RGB8)
	rgb.set_pixel(0, 0, Color8(10, 20, 30))
	check(Adapter.image_rgba8(rgb) == PackedByteArray([10, 20, 30, 255]), "rgba")
	var grey := Image.create(1, 1, false, Image.FORMAT_L8)
	grey.set_pixel(0, 0, Color8(77, 77, 77))
	check(Adapter.image_bytes(grey) == PackedByteArray([77]), "bytes")


func test_load_image_reports_unreadable_files() -> void:
	var errors: Array[String] = []
	check(Adapter.load_image("user://no_such.png", errors) == null and errors.size() == 1, "missing")
	DirAccess.make_dir_recursive_absolute(SCRATCH)
	var bad := SCRATCH.path_join("bad.png")
	var file := FileAccess.open(bad, FileAccess.WRITE)
	file.store_string("not a png")
	file.close()
	check(Adapter.load_image(bad, errors) == null and errors.size() == 2, "unreadable")
	Builder.remove_tree(SCRATCH)


func test_make_terrain3d_is_null_without_the_extension() -> void:
	if Adapter.has_terrain3d():
		return
	check(Adapter.make_terrain3d(PackedFloat32Array(), PackedByteArray(), PackedByteArray(), 0, 0, 1.0, Vector3.ZERO) == null, "null")


func test_faces_body_is_a_triangle_mesh() -> void:
	var faces := PackedVector3Array([Vector3.ZERO, Vector3.BACK, Vector3.RIGHT])
	var body := Adapter.make_faces_body(faces)
	var shape: ConcavePolygonShape3D = (body.get_child(0) as CollisionShape3D).shape
	check(shape != null and shape.get_faces().size() == 3, "one triangle")
	check(body.name == "Terrain", "named like the terrain")
	body.free()


func test_add_reports_the_holes() -> void:
	var root := Node3D.new()
	var errors: Array[String] = []
	var result := Feature.add(_manifest(), SCRATCH, root, WorldOrigin.at([0.0, 0.0, 0.0]), errors)
	check(result["holes"] == 1, "one hole cell")
	# Without Terrain3D the fixture's hole cell turns the collision into a triangle mesh.
	if result["mode"] == Feature.MODE_HEIGHTMAP:
		check((root.get_node("Terrain").get_child(0) as CollisionShape3D).shape is ConcavePolygonShape3D, "mesh shape")
	root.free()
	Builder.remove_tree(SCRATCH)

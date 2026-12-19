## Unit tests for tests/runtime/stbg_fixture_builder.gd.
extends "res://tests/unit_test.gd"

const Builder := preload("res://tests/runtime/stbg_fixture_builder.gd")

const SCRATCH := "user://stbg_fixture_test"


func test_docs_root_finds_the_published_examples() -> void:
	check(DirAccess.dir_exists_absolute(Builder.docs_root()), Builder.docs_root())


func test_build_all_writes_a_package_per_example_and_the_variant() -> void:
	var folders := Builder.build_all(Builder.docs_root(), SCRATCH)
	check(folders.size() >= 3, "folders %s" % [folders])
	for folder in folders:
		check(FileAccess.file_exists(folder.path_join("manifest.json")), folder)
	Builder.remove_tree(SCRATCH)


func test_with_instances_adds_a_lod_and_an_instance_set() -> void:
	var path := Builder.docs_root().path_join("0.2.0").path_join(Builder.EXAMPLE_FILE)
	var variant := Builder.with_instances(JSON.parse_string(FileAccess.get_file_as_string(path)))
	check(variant["meshes"].size() == 2 and variant["instances"].size() == 1, "shape")
	check(variant["meshes"][1]["lod"] == 1 and variant["lod_groups"].size() == 1, "lod")


func test_write_package_names_every_file_the_manifest_does() -> void:
	var path := Builder.docs_root().path_join("0.2.0").path_join(Builder.EXAMPLE_FILE)
	var manifest := Builder.with_instances(JSON.parse_string(FileAccess.get_file_as_string(path)))
	var folder := Builder.write_package(manifest, SCRATCH)
	for mesh: Dictionary in manifest["meshes"]:
		check(FileAccess.file_exists(folder.path_join(mesh["file"])), mesh["file"])
	check(FileAccess.file_exists(folder.path_join(manifest["road_surface"]["file"])), "road grid")
	check(FileAccess.file_exists(folder.path_join(manifest["instances"][0]["file"])), "instances")
	Builder.remove_tree(SCRATCH)


func test_buffers_have_the_documented_size() -> void:
	check(Builder.instance_buffer(3).size() == 16 + 48 * 3, "instance bytes")
	check(Builder.road_buffer(4, 3).size() == 16 + 5 * 12, "road bytes")


func test_header_and_private_writers() -> void:
	var header := Builder._header("STBI", 7, 12)
	check(header.size() == 16 and header.decode_u32(8) == 7 and header.decode_u32(12) == 12, "header")
	Builder._write_bytes(SCRATCH.path_join("a/b.bin"), header)
	check(FileAccess.get_file_as_bytes(SCRATCH.path_join("a/b.bin")) == header, "bytes")
	Builder._write_texture(SCRATCH.path_join("t.exr"))
	check(FileAccess.file_exists(SCRATCH.path_join("t.exr")), "exr")
	check(Builder._quad(["a", "b"]).get_surface_count() == 2, "quad surfaces")
	Builder.remove_tree(SCRATCH)


func test_remove_tree_deletes_nested_folders() -> void:
	Builder._write_bytes(SCRATCH.path_join("x/y/z.bin"), PackedByteArray([1]))
	Builder.remove_tree(SCRATCH)
	check(not DirAccess.dir_exists_absolute(SCRATCH), "still there")


func test_with_grass_adds_terrain_and_grass_maps_that_write_out() -> void:
	var path := Builder.docs_root().path_join("0.2.0").path_join(Builder.EXAMPLE_FILE)
	var manifest := Builder.with_grass(JSON.parse_string(FileAccess.get_file_as_string(path)))
	check(manifest["terrain"] != null and manifest["vegetation"]["grass"] != null, "blocks")
	Builder.write_package(manifest, SCRATCH)
	for name: String in manifest["vegetation"]["grass"].values():
		check(FileAccess.file_exists(SCRATCH.path_join(name)), name)
	Builder.remove_tree(SCRATCH)

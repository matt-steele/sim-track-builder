## Unit tests for addons/stbg_runtime/loader/manifest_migrations.gd.
extends "res://tests/unit_test.gd"

const Migrations := preload("res://addons/stbg_runtime/loader/manifest_migrations.gd")
const Reader := preload("res://addons/stbg_runtime/loader/package_reader.gd")
const Builder := preload("res://tests/runtime/stbg_fixture_builder.gd")

const SCRATCH := "user://stbg_migration_test"


## The published example manifest of one format version folder.
func _example(version: String) -> Dictionary:
	var path := Builder.docs_root().path_join(version).path_join(Builder.EXAMPLE_FILE)
	return JSON.parse_string(FileAccess.get_file_as_string(path))


func test_to_version_upgrades_0_1_to_0_3_without_touching_the_input() -> void:
	var old := _example("0.1.0")
	var upgraded := Migrations.to_version(old, "0.3.0")
	check(upgraded["format_version"] == "0.3.0", "version %s" % upgraded["format_version"])
	check(old["format_version"] == "0.1.0", "input was modified")
	check(upgraded["meshes"] == old["meshes"], "data changed")


func test_to_version_leaves_a_current_manifest_alone() -> void:
	var current := _example("0.3.0")
	check(Migrations.to_version(current, "0.3.0") == current, "current manifest changed")


func test_to_version_ignores_unreadable_versions() -> void:
	var junk := {"format_version": "soon"}
	check(Migrations.to_version(junk, "0.2.0") == junk, "bad manifest version")
	check(Migrations.to_version(_example("0.3.0"), "later") == _example("0.3.0"), "bad target")


func test_step_from_passes_an_unknown_minor_through() -> void:
	var manifest := {"format_version": "0.9.0"}
	check(Migrations._step_from(9, manifest) == manifest, "unknown step changed it")


func test_from_0_1_keeps_the_manifest() -> void:
	var manifest := _example("0.1.0")
	check(Migrations._from_0_1(manifest) == manifest, "0.1 step changed data")


func test_from_0_2_keeps_the_manifest() -> void:
	var manifest := _example("0.2.0")
	check(Migrations._from_0_2(manifest) == manifest, "0.2 step changed data")


func test_read_upgrades_an_older_package() -> void:
	DirAccess.make_dir_recursive_absolute(SCRATCH)
	var file := FileAccess.open(SCRATCH.path_join("manifest.json"), FileAccess.WRITE)
	file.store_string(JSON.stringify(_example("0.1.0")))
	file.close()
	var read: Dictionary = Reader.read(SCRATCH)
	check(read["errors"].is_empty(), "errors %s" % [read["errors"]])
	check(read["manifest"]["format_version"] == "0.3.0", "not upgraded")
	Builder.remove_tree(SCRATCH)

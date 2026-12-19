## Unit tests for addons/stbg_runtime/loader/package_reader.gd.
extends "res://tests/unit_test.gd"

const Reader := preload("res://addons/stbg_runtime/loader/package_reader.gd")
const Builder := preload("res://tests/runtime/stbg_fixture_builder.gd")

const SCRATCH := "user://stbg_reader_test"


## The published 0.2.0 example manifest.
func _example() -> Dictionary:
	var path := Builder.docs_root().path_join("0.2.0").path_join(Builder.EXAMPLE_FILE)
	return JSON.parse_string(FileAccess.get_file_as_string(path))


func test_check_compatibility_accepts_the_example() -> void:
	check(Reader.check_compatibility(_example()).is_empty(), "example refused")


func test_check_compatibility_names_each_problem() -> void:
	var manifest := _example()
	manifest["format"] = "other"
	manifest.erase("meshes")
	var errors := Reader.check_compatibility(manifest)
	check(errors.size() == 2, "expected 2 errors, got %s" % [errors])


func test_versions_other_major_newer_minor_and_newer_runtime_are_refused() -> void:
	var major := _example()
	major["format_version"] = "1.0.0"
	check(Reader.check_compatibility(major).size() == 1, "major")
	var minor := _example()
	minor["format_version"] = "0.3.0"
	check(Reader.check_compatibility(minor).size() == 1, "minor")
	var runtime := _example()
	runtime["min_runtime_version"] = "0.3.0"
	check(Reader.check_compatibility(runtime).size() == 1, "runtime")
	var junk := _example()
	junk["format_version"] = "soon"
	check(Reader.check_compatibility(junk).size() == 1, "junk")


func test_older_minor_versions_are_read() -> void:
	var older := _example()
	older["format_version"] = "0.1.0"
	older["min_runtime_version"] = "0.1.0"
	check(Reader.check_compatibility(older).is_empty(), "0.1.0 refused")


func test_read_reports_missing_and_broken_manifests() -> void:
	DirAccess.make_dir_recursive_absolute(SCRATCH)
	var missing: Dictionary = Reader.read(SCRATCH)
	check(missing["errors"].size() == 1 and missing["manifest"].is_empty(), "missing")
	var file := FileAccess.open(SCRATCH.path_join("manifest.json"), FileAccess.WRITE)
	file.store_string("[1, 2")
	file.close()
	check(Reader.read(SCRATCH)["errors"].size() == 1, "broken json")
	Builder.remove_tree(SCRATCH)


func test_read_returns_the_manifest_of_a_good_package() -> void:
	var folder := Builder.write_package(_example(), SCRATCH)
	var read: Dictionary = Reader.read(folder)
	check(read["errors"].is_empty(), "errors %s" % [read["errors"]])
	check(read["manifest"]["track"]["id"] == _example()["track"]["id"], "manifest")
	Builder.remove_tree(SCRATCH)

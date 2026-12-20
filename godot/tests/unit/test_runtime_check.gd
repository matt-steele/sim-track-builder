## Unit tests for tests/runtime_check.gd.
extends "res://tests/unit_test.gd"

const Grass := preload("res://addons/stbg_runtime/loader/grass_tiers.gd")

const Check := preload("res://tests/runtime_check.gd")
const Builder := preload("res://tests/runtime/stbg_fixture_builder.gd")

const SCRATCH := "user://stbg_check_test"


func test_run_passes_on_the_published_examples_and_rejects_bad_arguments() -> void:
	check(Check.run(PackedStringArray([Builder.docs_root(), SCRATCH])) == Check.EXIT_OK, "good run")
	check(Check.run(PackedStringArray()) == Check.EXIT_USAGE, "usage")
	check(Check.run(PackedStringArray([SCRATCH.path_join("none"), SCRATCH])) == Check.EXIT_FAILED, "no fixtures")
	Builder.remove_tree(SCRATCH)


func test_check_package_names_what_is_wrong() -> void:
	var folders := Builder.build_all(Builder.docs_root(), SCRATCH)
	check(Check.check_package(folders[0]).is_empty(), "clean package")
	DirAccess.remove_absolute(folders[0].path_join("meshes/road_x0_z0.glb"))
	check(not Check.check_package(folders[0]).is_empty(), "broken package")
	DirAccess.remove_absolute(folders[0].path_join("manifest.json"))
	check(Check.check_package(folders[0]).size() == 1, "no manifest")
	Builder.remove_tree(SCRATCH)


func test_expected_stats_counts_the_manifest() -> void:
	var manifest := {"chunks": [1, 2], "meshes": [{"render": true, "collision": true}, {"render": false, "collision": true}], "instances": [{"count": 4}]}
	check(Check.expected_stats(manifest) == {"chunks": 2, "meshes": 1, "bodies": 2, "instances": 4, "terrain": 0, "holes": 0, "grass_tiers": 0}, "stats")


func test_expected_stats_counts_terrain_samples() -> void:
	var manifest := {"chunks": [], "meshes": [], "instances": [], "terrain": {"size": [4, 3]}}
	check(Check.expected_stats(manifest)["terrain"] == 12, "samples")


func test_expected_stats_counts_grass_tiers() -> void:
	var manifest := {"chunks": [], "meshes": [], "instances": [], "vegetation": {"grass": {}}}
	check(Check.expected_stats(manifest)["grass_tiers"] == Grass.TIERS.size(), "every tier")


func test_expected_stats_counts_holes_in_the_package() -> void:
	var manifest := Builder.with_terrain({"chunks": [], "meshes": [], "instances": []})
	Builder.write_terrain(manifest["terrain"], SCRATCH)
	check(Check.expected_stats(manifest, SCRATCH)["holes"] == 1, "one hole cell in the fixture")
	check(Check.expected_stats(manifest)["holes"] == 0, "no folder, no count")
	Builder.remove_tree(SCRATCH)

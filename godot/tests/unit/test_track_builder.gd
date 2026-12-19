## Unit tests for addons/stbg_runtime/features/track_builder.gd.
extends "res://tests/unit_test.gd"

const TrackBuilder := preload("res://addons/stbg_runtime/features/track_builder.gd")
const WorldOrigin := preload("res://addons/stbg_runtime/loader/world_origin.gd")
const Builder := preload("res://tests/runtime/stbg_fixture_builder.gd")

const SCRATCH := "user://stbg_builder_test"


## The richer fixture on disk.
func _manifest() -> Dictionary:
	var path := Builder.docs_root().path_join("0.2.0").path_join(Builder.EXAMPLE_FILE)
	var manifest := Builder.with_instances(JSON.parse_string(FileAccess.get_file_as_string(path)))
	Builder.write_package(manifest, SCRATCH)
	return manifest


func test_build_makes_the_scene_and_counts_it() -> void:
	var built := TrackBuilder.build(_manifest(), SCRATCH, WorldOrigin.at([0, 0, 0]))
	check(built["errors"].is_empty(), "errors %s" % [built["errors"]])
	check(built["stats"] == {"chunks": 1, "meshes": 2, "bodies": 1, "instances": 3, "terrain": 0, "holes": 0, "grass": 0, "grass_tiers": 0}, "stats %s" % [built["stats"]])
	check(built["root"].has_node("x0_z0/rock"), "instances under their chunk")
	built["root"].free()
	Builder.remove_tree(SCRATCH)


func test_chunks_sit_relative_to_the_world_origin() -> void:
	var built := TrackBuilder.build(_manifest(), SCRATCH, WorldOrigin.at([400.0, 10.0, 450.0]))
	var chunk: Node3D = built["root"].get_node("x0_z0")
	check(chunk.position.is_equal_approx(Vector3(100.0, 2.5, 50.0)), "chunk at %s" % chunk.position)
	built["root"].free()
	Builder.remove_tree(SCRATCH)

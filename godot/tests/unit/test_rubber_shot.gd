## Unit tests for visual/rubber_shot.gd (STBG-27).
extends "res://tests/unit_test.gd"

const Shot := preload("res://visual/rubber_shot.gd")


## A stand-in feedback source: counts contacts and hands out a small fixed layer.
class FakeSession extends RefCounted:
	var contacts := 0

	func contact(_s: float, _t: float, _slip: float, _surface_class: String) -> bool:
		contacts += 1
		return true

	func layer_texels(_id: String) -> Dictionary:
		return {"columns": 2, "rows": 2, "r8": PackedByteArray([0, 255, 0, 255])}

	func rubber_id() -> String:
		return "rubber"

	func wear_id() -> String:
		return "wear"


func test_manifest_describes_an_open_arc_with_a_matching_grid() -> void:
	var data := Shot.manifest()
	var samples: Array = data["racing_line"]["samples"]
	check(samples.size() == int(Shot.LENGTH_M / Shot.SAMPLE_M), "one sample per step")
	check(not data["track"]["closed"], "point to point")
	check_near(samples[0]["position"][0], 0.0, "starts at the origin")
	# Heading -Z at the start, swinging towards +X.
	check_near(samples[0]["forward"][2], -1.0, "heads north")
	check(samples[10]["position"][0] > 0.0, "curves right")
	check(data["road_surface"] == Shot.grid(), "grid attached")


func test_grid_covers_the_road_one_cell_per_metre() -> void:
	var grid := Shot.grid()
	check(grid["columns"] == 121 and grid["rows"] == 8, "cells %s" % [grid])
	check_near(grid["across_min_m"], -4.0, "from the left edge")


func test_road_mesh_has_two_vertices_per_sample_and_a_quad_between_pairs() -> void:
	var data := Shot.manifest()
	var count: int = data["racing_line"]["samples"].size()
	var instance := Shot.road_mesh(data)
	var arrays := instance.mesh.surface_get_arrays(0)
	if not arrays.is_empty():
		check(arrays[Mesh.ARRAY_VERTEX].size() == 2 * count, "vertices")
		check(arrays[Mesh.ARRAY_INDEX].size() == 6 * (count - 1), "indices")
	check(instance.mesh.get_surface_count() == 1, "one surface")
	instance.free()


func test_drive_lays_contacts_down_both_wheel_paths_every_pass() -> void:
	var session := FakeSession.new()
	Shot.drive(session)
	var steps := int((Shot.RUBBER_TO_M - Shot.RUBBER_FROM_M) / Shot.CELL_M) + 1
	check(session.contacts == Shot.RUBBER_PASSES * steps * 2, "contacts %d" % session.contacts)


func test_build_binds_the_layers_to_a_road_with_a_light_and_a_camera() -> void:
	var built := Shot.build(FakeSession.new())
	var root: Node3D = built["root"]
	check(root.get_child_count() == 4, "road, sun, camera, environment")
	check(built["feature"].texture_for("rubber") != null, "rubber bound")
	var road: MeshInstance3D = root.get_child(0)
	check(road.material_override.get_shader_parameter("rubber_strength") > 0.0, "layer on")
	root.free()


func test_new_session_exists_only_with_the_extension() -> void:
	var session := Shot.new_session()
	check((session != null) == ClassDB.class_exists("StbgFeedback"), "session follows the extension")


func test_shows_rubber_is_true_only_when_the_frames_differ() -> void:
	var clean := Image.create(20, 20, false, Image.FORMAT_RGB8)
	clean.fill(Color(0.5, 0.5, 0.5))
	var marked := clean.duplicate()
	marked.fill_rect(Rect2i(0, 0, 10, 10), Color(0.1, 0.1, 0.1))
	check(Shot.shows_rubber({Shot.CLEAN_NAME: clean, Shot.RUBBER_NAME: marked}), "marked frame differs")
	check(not Shot.shows_rubber({Shot.CLEAN_NAME: clean, Shot.RUBBER_NAME: clean.duplicate()}), "same frame")


func test_take_draws_both_frames_and_frees_the_scene() -> void:
	var before := tree.root.get_child_count()
	var pictures: Dictionary = await Shot.take(tree)
	if ClassDB.class_exists("StbgFeedback"):
		check(pictures.has(Shot.CLEAN_NAME) and pictures.has(Shot.RUBBER_NAME), "both frames")
	else:
		check(pictures.is_empty(), "nothing without the extension")
	check(tree.root.get_child_count() == before, "scene freed")

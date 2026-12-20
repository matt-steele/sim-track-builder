## Unit tests for addons/stbg_viewer/viewer_app.gd.
extends "res://tests/unit_test.gd"

const ViewerApp := preload("res://addons/stbg_viewer/viewer_app.gd")


func test_first_package_finds_the_stbg_folder() -> void:
	var dropped := PackedStringArray(["C:/x/readme.txt", "C:/x/cholla.stbg/", "C:/y/b.stbg"])
	check(ViewerApp.first_package(dropped) == "C:/x/cholla.stbg/", "first package")
	check(ViewerApp.first_package(PackedStringArray(["a.txt"])) == "", "none")


func test_summarize_reports_a_failure_with_its_errors() -> void:
	var text := ViewerApp.summarize({"ok": false, "root": null, "errors": ["bad manifest"], "stats": {}})
	check(text.contains("Could not open") and text.contains("bad manifest"), text)


func test_summarize_reports_stats_and_problems() -> void:
	var root := Node3D.new()
	var good := ViewerApp.summarize({"ok": true, "root": root, "errors": [], "stats": {"chunks": 4}})
	check(good.contains("chunks 4"), good)
	var partial := ViewerApp.summarize({"ok": false, "root": root, "errors": ["a", "b"], "stats": {}})
	check(partial.contains("2 problems"), partial)
	root.free()


func test_bounds_of_merges_visible_meshes() -> void:
	var root: Node3D = add(Node3D.new())
	for x in [0.0, 10.0]:
		var mesh := MeshInstance3D.new()
		mesh.mesh = BoxMesh.new()
		root.add_child(mesh)
		mesh.position = Vector3(x, 0.0, 0.0)
	check(ViewerApp.bounds_of(root).size.x > 10.0, "spans both boxes")
	var empty := Node3D.new()
	check(ViewerApp.bounds_of(empty).size == Vector3.ZERO, "empty")
	empty.free()


func test_open_package_reports_a_missing_folder_without_a_scene() -> void:
	var app: Node3D = add(ViewerApp.new())
	check(not app.open_package("/no/such/folder.stbg"), "did not load")
	check(app._status.text.begins_with("Could not open"), app._status.text)


func test_fallback_light_is_added_once() -> void:
	var app: Node3D = add(ViewerApp.new())
	var root := Node3D.new()
	app._add_fallback_light(root)
	app._add_fallback_light(root)
	check(root.find_children("*", "WorldEnvironment", true, false).size() == 1, "one environment")
	root.free()


func test_dropping_a_non_package_says_what_to_drop() -> void:
	var app: Node3D = add(ViewerApp.new())
	app._on_files_dropped(PackedStringArray(["notes.txt"]))
	check(app._status.text == ViewerApp.NO_PACKAGE_DROPPED, app._status.text)


func test_start_pose_prefers_the_racing_line_then_spawns() -> void:
	var line := {"position": [1.0, 2.0, 3.0], "forward": [0.0, 0.0, -1.0]}
	var spawn := {"position": [9.0, 9.0, 9.0], "forward": [1.0, 0.0, 0.0]}
	var both := ViewerApp.start_pose({"racing_line": {"samples": [line]}, "spawns": [spawn]})
	check(both["position"] == Vector3(1.0, 2.0, 3.0), "racing line first")
	var only_spawn := ViewerApp.start_pose({"spawns": [spawn]})
	check(only_spawn["position"] == Vector3(9.0, 9.0, 9.0), "spawn fallback")
	check(ViewerApp.start_pose({}).is_empty(), "nothing to start from")


func test_start_pose_ignores_a_malformed_start() -> void:
	var bad := {"position": [1.0], "forward": [0.0, 0.0, -1.0]}
	check(ViewerApp.start_pose({"racing_line": {"samples": [bad]}}).is_empty(), "short vector")


func test_turn_off_sdfgi_clears_it_in_every_environment() -> void:
	var root := Node3D.new()
	var holder := WorldEnvironment.new()
	holder.environment = Environment.new()
	holder.environment.sdfgi_enabled = true
	root.add_child(holder)
	root.add_child(WorldEnvironment.new())
	ViewerApp.turn_off_sdfgi(root)
	check(not holder.environment.sdfgi_enabled, "sdfgi off")
	root.free()

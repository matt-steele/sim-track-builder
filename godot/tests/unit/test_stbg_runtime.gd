## Unit tests for addons/stbg_runtime/stbg_runtime.gd.
extends "res://tests/unit_test.gd"

const Runtime := preload("res://addons/stbg_runtime/stbg_runtime.gd")
const Builder := preload("res://tests/runtime/stbg_fixture_builder.gd")

const SCRATCH := "user://stbg_runtime_test"


func test_load_track_loads_every_fixture() -> void:
	for folder in Builder.build_all(Builder.docs_root(), SCRATCH):
		var loaded := Runtime.load_track(folder)
		check(loaded["ok"] and loaded["root"] != null, "%s: %s" % [folder.get_file(), loaded["errors"]])
		check(loaded["manifest"]["format"] == "stbg", "manifest kept")
		if loaded["root"] != null:
			loaded["root"].free()
	Builder.remove_tree(SCRATCH)


func test_load_track_refuses_a_package_it_cannot_read() -> void:
	var loaded := Runtime.load_track(SCRATCH.path_join("nothing.stbg"))
	check(not loaded["ok"] and loaded["root"] == null and loaded["errors"].size() == 1, "missing package")


func test_load_track_reports_asset_errors_but_still_returns_the_scene() -> void:
	var folders := Builder.build_all(Builder.docs_root(), SCRATCH)
	DirAccess.remove_absolute(folders[0].path_join("meshes/road_x0_z0.glb"))
	var loaded := Runtime.load_track(folders[0])
	check(not loaded["ok"] and loaded["root"] != null and loaded["errors"].size() == 1, "partial load")
	loaded["root"].free()
	Builder.remove_tree(SCRATCH)


func test_load_track_measures_the_scene_cost_and_checks_it_against_a_budget() -> void:
	var folders := Builder.build_all(Builder.docs_root(), SCRATCH)
	var loaded := Runtime.load_track(folders[0])
	check(loaded["stats"]["cost"]["draw_calls"] > 0, "cost measured: %s" % [loaded["stats"]])
	check(Runtime.budget_problems(loaded).is_empty(), "fixture fits the default tier")
	# A tier with no room for even one triangle reports the overrun.
	loaded["stats"]["cost"]["triangles"] = 999999999
	check(Runtime.budget_problems(loaded, "low").size() == 1, "over budget")
	loaded["root"].free()
	check(Runtime.budget_problems(loaded).is_empty(), "no scene, no problems")
	Builder.remove_tree(SCRATCH)

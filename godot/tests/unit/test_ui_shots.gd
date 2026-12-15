## Unit tests for visual/ui_shots.gd.
extends "res://tests/unit_test.gd"

const UiShots := preload("res://visual/ui_shots.gd")


func test_take_returns_every_state_and_frees_the_editor() -> void:
	var before := tree.root.get_child_count()
	var pictures: Dictionary = await UiShots.take(tree)
	check(pictures.has("ui_default") and pictures.has("ui_preset_selected"), "both shots")
	check(pictures.has("ui_elevation_view"), "elevation view shot")
	check(pictures.has("ui_preview_3d"), "3D preview shot")
	check(pictures.has("ui_kerbs"), "kerbs shot")
	check(pictures.has("ui_preview_kerbs"), "kerbs in 3D shot")
	check(pictures.has("ui_preview_walls"), "walls in 3D shot")
	check(tree.root.get_child_count() == before, "editor freed")


func test_grab_returns_an_image_when_there_is_a_renderer() -> void:
	# The headless test runner has a dummy renderer with no picture; CI's visual job grabs for real.
	if DisplayServer.get_name() == "headless":
		check(true, "nothing to grab without a renderer")
		return
	check(UiShots._grab(tree) is Image, "the window as an image")


func test_settle_waits_for_frames() -> void:
	await UiShots._settle(tree)
	check(true, "returns after the settle frames")


func test_add_hills_adds_a_banked_point() -> void:
	var s := TrackSession.new()
	s.load_preset(UiShots.PRESET_INDEX)
	UiShots._add_hills(s)
	var points: Array = s.elevation_points()
	check(points.size() == UiShots.ELEVATION_POINTS.size(), "points added")
	check(not points[points.size() - 1]["linked"], "last point split")
	check_near(points[points.size() - 1]["left_m"], UiShots.BANKED_LEFT_M, "banked")

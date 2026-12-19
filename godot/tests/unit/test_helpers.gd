## Unit tests for the shared test fixtures.
extends "res://tests/unit_test.gd"

const Helpers := preload("res://tests/helpers.gd")


func test_stadium_is_a_closed_circuit() -> void:
	var s := Helpers.stadium()
	check(s.element_count() == 4 and s.loop_state()["closed"], "not closed")


func test_temp_folders_are_made_and_removed() -> void:
	var dir := Helpers.temp_folder("helpers")
	DirAccess.make_dir_recursive_absolute(dir.path_join("a/b"))
	FileAccess.open(dir.path_join("a/f.txt"), FileAccess.WRITE).store_string("x")
	check(DirAccess.dir_exists_absolute(dir.path_join("a/b")), "not made")
	Helpers.remove_folder(dir)
	check(not DirAccess.dir_exists_absolute(dir), "not removed")
	Helpers.remove_folder(dir)


func test_beside_left_and_add_area_place_a_gravel_trap() -> void:
	var s := Helpers.stadium()
	var at := Helpers.beside_left(s, 150.0, 20.0)
	var edge := Helpers.beside_left(s, 150.0, 0.0)
	check_near(at.distance_to(edge), 20.0, "out from the edge")
	check(Helpers.add_area(s) == "a1", "area not added")
	check(s.runoff_views().size() == 1, "no area view")


func test_press_toggles_a_disabled_button_and_emits() -> void:
	var button := Button.new()
	button.toggle_mode = true
	button.disabled = true
	var seen := [0]
	button.toggled.connect(func(_on: bool) -> void: seen[0] += 1)
	Helpers.press(button, true)
	check(button.button_pressed and seen[0] == 1, "press emits")
	Helpers.press(button, false)
	check(not button.button_pressed and seen[0] == 2, "release emits")
	button.free()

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

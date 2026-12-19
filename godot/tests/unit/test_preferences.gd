## Unit tests for ui/preferences.gd.
extends "res://tests/unit_test.gd"

const Preferences := preload("res://ui/preferences.gd")
const Helpers := preload("res://tests/helpers.gd")


## A preferences object backed by a file inside `folder`.
func _prefs(folder: String) -> RefCounted:
	return Preferences.new(folder.path_join("prefs.cfg"))


func test_default_path_is_used_when_none_is_given() -> void:
	check(Preferences.new().path == Preferences.DEFAULT_PATH, "default path")


func test_load_of_a_missing_file_fails_and_leaves_fallbacks() -> void:
	var folder := Helpers.temp_folder("prefs-missing")
	var prefs := _prefs(folder)
	check(not prefs.load_file(), "missing file loaded")
	check(prefs.get_text("x", "fallback") == "fallback", "fallback")
	Helpers.remove_folder(folder)


func test_values_survive_a_save_and_load() -> void:
	var folder := Helpers.temp_folder("prefs-roundtrip")
	var prefs := _prefs(folder)
	check(prefs.set_text(Preferences.KEY_TRACK_ID, "monza"), "not saved")
	var again := _prefs(folder)
	check(again.load_file() and again.get_text(Preferences.KEY_TRACK_ID) == "monza", "text lost")
	Helpers.remove_folder(folder)


func test_put_value_and_get_value_keep_any_type_once_saved() -> void:
	var folder := Helpers.temp_folder("prefs-values")
	var prefs := _prefs(folder)
	prefs.put_value("v", Vector2(1, 2))
	check(prefs.save_file(), "not saved")
	var again := _prefs(folder)
	again.load_file()
	check(again.get_value("v") == Vector2(1, 2), "vector lost")
	check(again.get_value("none", 5) == 5, "fallback")
	Helpers.remove_folder(folder)


func test_folder_returns_only_existing_folders() -> void:
	var folder := Helpers.temp_folder("prefs-folder")
	var prefs := _prefs(folder)
	prefs.set_text(Preferences.KEY_OPEN_FOLDER, folder)
	check(prefs.folder(Preferences.KEY_OPEN_FOLDER, "fb") == folder, "existing folder")
	prefs.set_text(Preferences.KEY_OPEN_FOLDER, folder.path_join("gone"))
	check(prefs.folder(Preferences.KEY_OPEN_FOLDER, "fb") == "fb", "missing folder not replaced")
	check(prefs.folder("unset", "fb") == "fb", "unset key")
	Helpers.remove_folder(folder)


func test_save_to_an_unwritable_path_reports_failure() -> void:
	var prefs := Preferences.new("user://no-such-folder-xyz/prefs.cfg")
	check(not prefs.save_file(), "save should fail")


func test_a_missing_key_gives_the_fallback_even_when_it_is_null() -> void:
	var prefs := Preferences.new("user://never-written.cfg")
	check(prefs.get_value("window") == null, "null fallback")
	check(prefs.get_value("window", 7) == 7, "value fallback")
	check(prefs.get_text("window", "x") == "x", "text fallback")


func test_recent_files_put_the_newest_first_once_and_cap_the_list() -> void:
	var prefs := _prefs(Helpers.temp_folder("prefs-recent"))
	check(prefs.recent_files().is_empty(), "starts empty")
	prefs.put_value(Preferences.KEY_RECENT_FILES, "not a list")
	check(prefs.recent_files().is_empty(), "a wrong type reads as empty")
	for i in Preferences.RECENT_LIMIT + 2:
		check(prefs.add_recent_file("/t/%d.stbtrack" % i), "saved")
	var files: PackedStringArray = prefs.recent_files()
	check(files.size() == Preferences.RECENT_LIMIT, "capped")
	check(files[0] == "/t/%d.stbtrack" % (Preferences.RECENT_LIMIT + 1), "newest first")
	prefs.add_recent_file(files[3])
	check(prefs.recent_files()[0] == files[3] and prefs.recent_files().size() == Preferences.RECENT_LIMIT, "moved, not duplicated")


func test_the_presets_file_is_beside_the_preferences() -> void:
	check(Preferences.PRESETS_PATH.begins_with("user://") and Preferences.PRESETS_PATH.ends_with(".json"), "presets path")

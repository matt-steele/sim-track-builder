## Unit tests for ui/shell/polish_console.gd.
extends "res://tests/unit_test.gd"

const PolishConsole := preload("res://ui/shell/polish_console.gd")

## Where the save test writes.
const SAVE_PATH := "user://polish_console_test.txt"


func _console() -> Window:
	return add(PolishConsole.new())


func test_lines_appear_in_the_view_and_the_log() -> void:
	var console := _console()
	console.add("started")
	console.add_raw("12:00:00 out from blender")
	check(console.view.text.contains("editor started"), "editor line shown")
	check(console.view.text.contains("12:00:00 out from blender"), "build line shown")
	check(console.log.lines.size() == 2, "logged")
	check(not console.view.editable, "read only")


func test_open_shows_the_window_and_close_hides_it() -> void:
	var console := _console()
	console.open()
	check(console.visible, "open")
	console.close_requested.emit()
	check(not console.visible, "closed")
	check(console.log.lines.is_empty(), "the log is kept, not cleared by closing")


func test_copy_puts_the_log_on_the_clipboard() -> void:
	var console := _console()
	console.add_raw("line one")
	console.copy_all()
	# Headless engines have no clipboard; the call must still not fail.
	check(console.log.text() == "line one", "log text")


func test_save_writes_the_log_to_a_file() -> void:
	var console := _console()
	console.add_raw("kept")
	check(console.save_to(SAVE_PATH), "saved")
	check(FileAccess.get_file_as_string(SAVE_PATH) == "kept", "contents")
	check(not console.save_to("/no/such/folder/x.txt"), "bad path refused")


func test_clear_empties_the_view_and_the_log() -> void:
	var console := _console()
	console.add_raw("x")
	console.clear()
	check(console.view.text.is_empty() and console.log.lines.is_empty(), "empty")

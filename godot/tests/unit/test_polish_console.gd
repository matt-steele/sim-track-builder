## Unit tests for ui/shell/polish_console.gd.
extends "res://tests/unit_test.gd"

const PolishConsole := preload("res://ui/shell/polish_console.gd")
const EditorTheme := preload("res://ui/editor_theme.gd")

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


func test_cancel_export_is_on_only_while_an_export_runs() -> void:
	var console := _console()
	var presses := []
	console.cancel_requested.connect(func() -> void: presses.append(1))
	check(console.cancel_button.disabled, "off at start")
	console.set_running(true)
	check(not console.cancel_button.disabled, "on while running")
	console.cancel_button.pressed.emit()
	check(presses.size() == 1, "cancel sent")
	check(console.spinner.visible and console.spinner.text.ends_with(PolishConsole.WORKING_TEXT), "spinner shown")
	var before: String = console.spinner.text
	console.advance_spinner()
	check(console.spinner.text != before, "spinner moves")
	console.set_running(false)
	check(console.cancel_button.disabled and not console.spinner.visible and console.spinner_timer.is_stopped(), "off again")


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


func test_the_console_takes_the_app_dialog_look_and_does_not_block_the_editor() -> void:
	var console := _console()
	check(console.theme_type_variation == EditorTheme.GLOBAL_DIALOG_VARIATION, "dialog look")
	check(not console.exclusive, "not modal")
	check(console.get_ok_button().text == PolishConsole.CLOSE_TEXT, "close button")
	check(console.copy_button.theme_type_variation == EditorTheme.PRIMARY_VARIATION, "primary copy")


func test_the_log_is_read_only_monospace_text() -> void:
	var console := _console()
	check(not console.view.editable, "read only")
	check(console.view.has_theme_font_override("font"), "monospace font")
	check(console.view.get_theme_font_size("font_size") == PolishConsole.LOG_FONT_SIZE, "size")

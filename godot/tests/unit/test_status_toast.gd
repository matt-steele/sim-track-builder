## Unit tests for ui/shell/status_toast.gd.
extends "res://tests/unit_test.gd"

const StatusToast := preload("res://ui/shell/status_toast.gd")
const EditorTheme := preload("res://ui/editor_theme.gd")


func _toast() -> PanelContainer:
	return add(StatusToast.new())


func test_starts_hidden() -> void:
	var toast := _toast()
	check(not toast.visible and not toast.label.visible and toast.timer.is_stopped(), "starts shown")
	check(toast.timer.one_shot and toast.timer.wait_time == StatusToast.DISMISS_S, "timer")


func test_a_message_shows_starts_the_countdown_and_is_logged() -> void:
	var toast := _toast()
	toast.show_message("bad", true)
	check(toast.visible and toast.label.visible and toast.label.text == "bad", "not shown")
	check(toast.label.get_theme_color("font_color") == EditorTheme.COLOUR_ERROR, "error colour")
	check(not toast.timer.is_stopped(), "no countdown")
	check(toast.log.entries.size() == 1 and toast.log.entries[0]["error"], "not logged")
	toast.show_message("fine", false)
	check(toast.label.get_theme_color("font_color") == StatusToast.NORMAL_COLOUR, "normal colour")


func test_the_countdown_running_out_clears_the_toast_but_keeps_the_history() -> void:
	var toast := _toast()
	toast.show_message("bad", true)
	toast.timer.timeout.emit()
	check(not toast.visible and toast.label.text == "" and toast.timer.is_stopped(), "not cleared")
	check(toast.log.entries.size() == 1, "history lost")


func test_the_close_button_clears_it_at_once() -> void:
	var toast := _toast()
	toast.show_message("bad", true)
	toast.close_button.pressed.emit()
	check(not toast.visible and not toast.label.visible, "close did nothing")


func test_an_empty_message_clears_without_logging() -> void:
	var toast := _toast()
	toast.show_message("x", false)
	toast.show_message("", false)
	check(not toast.visible and toast.log.entries.size() == 1, "empty message logged or kept")


func test_a_newer_message_restarts_the_countdown() -> void:
	var toast := _toast()
	toast.show_message("a", false)
	toast.timer.stop()
	toast.show_message("b", false)
	check(not toast.timer.is_stopped() and toast.label.text == "b", "countdown not restarted")

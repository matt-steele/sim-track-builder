## Unit tests for ui/shell/view_column.gd.
extends "res://tests/unit_test.gd"

const ViewColumn := preload("res://ui/shell/view_column.gd")


func test_builds_one_toggle_per_view_with_icons_and_tips() -> void:
	var column: PanelContainer = add(ViewColumn.new())
	check(column.buttons.size() == ViewColumn.ICONS.size(), "buttons")
	for button in column.buttons:
		check(button.icon != null and button.tooltip_text != "" and button.toggle_mode, "button set up")
	check(column.buttons[0].button_group == column.buttons[2].button_group, "one group")
	check(column.buttons[0].button_pressed, "map pressed at start")


func test_pressing_reports_and_show_current_presses_quietly() -> void:
	var column: PanelContainer = add(ViewColumn.new())
	var seen := []
	column.chosen.connect(func(which: int) -> void: seen.append(which))
	column.buttons[2].pressed.emit()
	check(seen == [2], "not reported")
	column.show_current(1)
	check(column.buttons[1].button_pressed and not column.buttons[0].button_pressed, "not pressed")
	check(seen == [2], "show_current reported")

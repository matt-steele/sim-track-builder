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


func test_buttons_are_enlarged() -> void:
	var column: PanelContainer = add(ViewColumn.new())
	for button in column.buttons:
		check(button.icon.get_width() == ViewColumn.ICON_SIZE, "icon size")
		check(button.custom_minimum_size == Vector2(ViewColumn.BUTTON_SIZE, ViewColumn.BUTTON_SIZE), "button size")


func test_drive_button_reports_and_shows_quietly() -> void:
	var column: PanelContainer = add(ViewColumn.new())
	var seen := []
	column.drive_toggled.connect(func(on: bool) -> void: seen.append(on))
	check(column.drive_button.icon != null and column.drive_button.tooltip_text == ViewColumn.DRIVE_TIP, "button set up")
	check(not column.drive_button.button_group and column.drive_button.toggle_mode, "an independent toggle")
	column.drive_button.button_pressed = true
	column.show_driving(false)
	check(seen == [true] and not column.drive_button.button_pressed, "toggle %s" % [seen])


func test_wheel_button_sits_under_the_views_and_there_is_no_layers_button() -> void:
	var column: PanelContainer = add(ViewColumn.new())
	var stack: VBoxContainer = column.get_child(0)
	check(stack.get_child(ViewColumn.ICONS.size()) == column.drive_button, "under the 3D icon")
	check(stack.get_child_count() == ViewColumn.ICONS.size() + 1, "nothing else in the column")
	check(column.get_combined_minimum_size().x == ViewColumn.COLUMN_WIDTH, "width constant")

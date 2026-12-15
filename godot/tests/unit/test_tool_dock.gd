## Unit tests for ui/shell/tool_dock.gd.
extends "res://tests/unit_test.gd"

const ToolDock := preload("res://ui/shell/tool_dock.gd")
const Tools := preload("res://ui/shell/tools.gd")


func test_builds_one_icon_per_tool_and_separators_between_groups() -> void:
	var dock: PanelContainer = add(ToolDock.new())
	check(dock.buttons.size() == Tools.TOOLS.size(), "buttons")
	check(not dock.buttons.has("export"), "export in the dock")
	var row: HBoxContainer = dock.get_child(0)
	var separators := row.get_children().filter(func(c: Node) -> bool: return c is VSeparator)
	check(separators.size() == Tools.GROUPS.size() - 1, "separators %d" % separators.size())
	check(dock.buttons["kerbs"].tooltip_text == "Kerbs (K)", "tip")


func test_press_reports_and_show_open_presses_one() -> void:
	var dock: PanelContainer = add(ToolDock.new())
	var seen := []
	dock.tool_pressed.connect(func(id: String) -> void: seen.append(id))
	dock.buttons["walls"].pressed.emit()
	check(seen == ["walls"], "not reported")
	dock.show_open("kerbs")
	check(dock.buttons["kerbs"].button_pressed and not dock.buttons["walls"].button_pressed, "show_open")
	dock.show_open("")
	check(not dock.buttons["kerbs"].button_pressed, "none open")
	var separator := ToolDock._separator()
	check(separator.custom_minimum_size == ToolDock.SEPARATOR_SIZE, "separator size")
	separator.free()

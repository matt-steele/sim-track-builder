## The tool dock (C+ design): a floating bar at the bottom centre of the canvas with
## one icon per editing tool, groups split by thin separators. The open tool's icon
## is pressed; pressing it again closes the tool. Export is not here (File menu).
extends PanelContainer

## The user pressed tool `id`'s icon.
signal tool_pressed(id: String)

const EditorTheme := preload("res://ui/editor_theme.gd")
const Icons := preload("res://ui/shell/icons.gd")
const Tools := preload("res://ui/shell/tools.gd")

## Padding inside the dock and gap between icons, pixels.
const PADDING := 5
const GAP := 2
## Size of a group separator, pixels.
const SEPARATOR_SIZE := Vector2(9, 22)

## The icon buttons, by tool id.
var buttons := {}


func _init() -> void:
	add_theme_stylebox_override("panel", EditorTheme.floating(PADDING))
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", GAP)
	add_child(row)
	var group := ""
	for tool: Dictionary in Tools.TOOLS:
		if group != "" and tool["group"] != group:
			row.add_child(_separator())
		group = tool["group"]
		var button := Button.new()
		button.icon = Icons.texture(tool["icon"])
		button.tooltip_text = Tools.tip(tool)
		button.toggle_mode = true
		button.theme_type_variation = EditorTheme.ICON_VARIATION
		button.pressed.connect(tool_pressed.emit.bind(tool["id"]))
		row.add_child(button)
		buttons[tool["id"]] = button


## A thin vertical line between groups.
static func _separator() -> VSeparator:
	var line := VSeparator.new()
	line.custom_minimum_size = SEPARATOR_SIZE
	return line


## Presses the icon of open tool `id` ("" for none) without reporting a press.
func show_open(id: String) -> void:
	for key: String in buttons:
		buttons[key].set_pressed_no_signal(key == id)

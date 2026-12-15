## The view switch (C+ design): Map, Elevation and 3D preview as icons stacked in a
## small floating column fixed at the top-right of the canvas, one pressed at a time.
extends PanelContainer

## The user picked view `which` (MapArea.View order).
signal chosen(which: int)

const EditorTheme := preload("res://ui/editor_theme.gd")
const Icons := preload("res://ui/shell/icons.gd")

## Icon names of the views, in MapArea.View order.
const ICONS := ["map", "elevation", "preview"]
## Tooltips of the views, in MapArea.View order (their shortcut is Ctrl+1 to 3).
const TIPS := ["Map (Ctrl+1)", "Elevation (Ctrl+2)", "3D preview (Ctrl+3)"]
## Padding inside the column and the gap between its buttons, pixels.
const PADDING := 5
const GAP := 2

## The buttons, in MapArea.View order.
var buttons: Array[Button] = []


func _init() -> void:
	add_theme_stylebox_override("panel", EditorTheme.box(EditorTheme.COLOUR_CARD, EditorTheme.RADIUS_CARD, EditorTheme.COLOUR_BORDER, PADDING, PADDING))
	var stack := VBoxContainer.new()
	stack.add_theme_constant_override("separation", GAP)
	add_child(stack)
	var group := ButtonGroup.new()
	for which in ICONS.size():
		var button := Button.new()
		button.icon = Icons.texture(ICONS[which])
		button.tooltip_text = TIPS[which]
		button.toggle_mode = true
		button.button_group = group
		button.theme_type_variation = EditorTheme.ICON_VARIATION
		button.pressed.connect(chosen.emit.bind(which))
		stack.add_child(button)
		buttons.append(button)
	show_current(0)


## Presses the button of view `which` without reporting a choice.
func show_current(which: int) -> void:
	for k in buttons.size():
		buttons[k].set_pressed_no_signal(k == which)

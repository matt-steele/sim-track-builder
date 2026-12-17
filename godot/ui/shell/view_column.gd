## The view switch (C+ design): Map, Elevation and 3D preview as icons stacked in a
## small floating column fixed at the top-right of the canvas, one pressed at a time.
extends PanelContainer

## The user picked view `which` (MapArea.View order).
signal chosen(which: int)
## The user switched the steering-wheel button: drive mode on or off.
signal drive_toggled(on: bool)

const EditorTheme := preload("res://ui/editor_theme.gd")
const Icons := preload("res://ui/shell/icons.gd")

## Icon names of the views, in MapArea.View order.
const ICONS := ["map", "elevation", "preview"]
## Tooltips of the views, in MapArea.View order (their shortcut is Ctrl+1 to 3).
const TIPS := ["Map (Ctrl+1)", "Elevation (Ctrl+2)", "3D preview (Ctrl+3)"]
## The drive button under the views: its icon name and tooltip.
const DRIVE_ICON := "wheel"
const DRIVE_TIP := "Drive the racing line in the 3D preview (Esc leaves)"
## Padding inside the column and the gap between its buttons, pixels.
const PADDING := 5
const GAP := 2
## Icon and button sizes, pixels: 75% larger than the 20 and 36 pixel originals.
const ICON_SIZE := 35
const BUTTON_SIZE := 63
## Width of the column, pixels: a button and the padding either side of it.
const COLUMN_WIDTH := BUTTON_SIZE + 2 * PADDING

## The buttons, in MapArea.View order.
var buttons: Array[Button] = []
## The steering-wheel toggle under them: pressed while the driver's-eye view is on.
var drive_button := Button.new()


func _init() -> void:
	add_theme_stylebox_override("panel", EditorTheme.floating(PADDING))
	var stack := VBoxContainer.new()
	stack.add_theme_constant_override("separation", GAP)
	add_child(stack)
	var group := ButtonGroup.new()
	for which in ICONS.size():
		var button := Button.new()
		button.icon = Icons.texture(ICONS[which], ICON_SIZE)
		button.tooltip_text = TIPS[which]
		button.toggle_mode = true
		button.custom_minimum_size = Vector2(BUTTON_SIZE, BUTTON_SIZE)
		button.button_group = group
		button.theme_type_variation = EditorTheme.ICON_VARIATION
		button.pressed.connect(chosen.emit.bind(which))
		stack.add_child(button)
		buttons.append(button)
	drive_button.icon = Icons.texture(DRIVE_ICON, ICON_SIZE)
	drive_button.tooltip_text = DRIVE_TIP
	drive_button.toggle_mode = true
	drive_button.custom_minimum_size = Vector2(BUTTON_SIZE, BUTTON_SIZE)
	drive_button.theme_type_variation = EditorTheme.ICON_VARIATION
	drive_button.toggled.connect(drive_toggled.emit)
	stack.add_child(drive_button)
	show_current(0)


## Presses the button of view `which` without reporting a choice.
func show_current(which: int) -> void:
	for k in buttons.size():
		buttons[k].set_pressed_no_signal(k == which)


## Shows the wheel button pressed (`driving`) or not, without reporting a change.
func show_driving(driving: bool) -> void:
	drive_button.set_pressed_no_signal(driving)

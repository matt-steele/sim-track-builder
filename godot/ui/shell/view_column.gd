## The view switch (C+ design): Map, Elevation and 3D preview as icons stacked in a
## small floating column fixed at the top-right of the canvas, one pressed at a time.
extends PanelContainer

## The user picked view `which` (MapArea.View order).
signal chosen(which: int)
## The user pressed the Layers button; `button` is it, so the popover can open beside it.
signal layers_pressed(button: Button)

const EditorTheme := preload("res://ui/editor_theme.gd")
const Icons := preload("res://ui/shell/icons.gd")

## Icon names of the views, in MapArea.View order.
const ICONS := ["map", "elevation", "preview"]
## Tooltips of the views, in MapArea.View order (their shortcut is Ctrl+1 to 3).
const TIPS := ["Map (Ctrl+1)", "Elevation (Ctrl+2)", "3D preview (Ctrl+3)"]
## The Layers button: its icon name and tooltip.
const LAYERS_ICON := "layers"
const LAYERS_TIP := "Map layers"
## Padding inside the column and the gap between its buttons, pixels.
const PADDING := 5
const GAP := 2
## Icon and button sizes, pixels: 75% larger than the 20 and 36 pixel originals.
const ICON_SIZE := 35
const BUTTON_SIZE := 63

## The buttons, in MapArea.View order.
var buttons: Array[Button] = []
## The Layers button under them, which opens the layers popover.
var layers_button := Button.new()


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
	stack.add_child(HSeparator.new())
	layers_button.icon = Icons.texture(LAYERS_ICON, ICON_SIZE)
	layers_button.tooltip_text = LAYERS_TIP
	layers_button.custom_minimum_size = Vector2(BUTTON_SIZE, BUTTON_SIZE)
	layers_button.theme_type_variation = EditorTheme.ICON_VARIATION
	layers_button.pressed.connect(func() -> void: layers_pressed.emit(layers_button))
	stack.add_child(layers_button)
	show_current(0)


## Presses the button of view `which` without reporting a choice.
func show_current(which: int) -> void:
	for k in buttons.size():
		buttons[k].set_pressed_no_signal(k == which)

## The middle of the editor window: a switch between the top-down map and the
## 3D preview, above whichever is showing. The map stays the home base; the
## preview redraws from the same TrackSession when it is shown.
extends VBoxContainer

const PreviewView := preload("res://ui/preview3d/preview_view.gd")

## Labels of the two views' switch buttons.
const MAP_LABEL := "Map"
const PREVIEW_LABEL := "3D preview"
## Padding round the switch row, pixels.
const SWITCH_PADDING := 8

## The top-down map, given by the editor window.
var map: Control
## The 3D preview.
var preview: SubViewportContainer = PreviewView.new()
var map_button := Button.new()
var preview_button := Button.new()


## Builds the area round the editor's map view.
func setup(map_view: Control) -> void:
	map = map_view
	add_theme_constant_override("separation", 0)
	add_child(_switch_row())
	for view in [map, preview]:
		view.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		view.size_flags_vertical = Control.SIZE_EXPAND_FILL
		add_child(view)
	show_preview(false)


## The row of two toggle buttons; exactly one is pressed.
func _switch_row() -> Control:
	var group := ButtonGroup.new()
	var row := HBoxContainer.new()
	for pair in [[map_button, MAP_LABEL, false], [preview_button, PREVIEW_LABEL, true]]:
		var button: Button = pair[0]
		button.text = pair[1]
		button.toggle_mode = true
		button.button_group = group
		button.pressed.connect(show_preview.bind(pair[2]))
		row.add_child(button)
	var margin := MarginContainer.new()
	for side in ["left", "right", "top", "bottom"]:
		margin.add_theme_constant_override("margin_" + side, SWITCH_PADDING)
	margin.add_child(row)
	return margin


## Shows the 3D preview (true) or the map (false).
func show_preview(on: bool) -> void:
	map.visible = not on
	preview.visible = on
	map_button.set_pressed_no_signal(not on)
	preview_button.set_pressed_no_signal(on)
	if on:
		preview.grab_focus.call_deferred()


## Passes the track to the preview, which redraws now or when it is next shown.
func show_session(session: TrackSession) -> void:
	preview.show_session(session)

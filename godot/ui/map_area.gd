## The middle of the editor window: a switch between the top-down map, the
## side-on Elevation view and the 3D preview, above whichever is showing. The map
## stays the home base; the other views redraw from the same TrackSession.
extends VBoxContainer

const PreviewView := preload("res://ui/preview3d/preview_view.gd")
const ElevationView := preload("res://ui/elevation/elevation_view.gd")

## The views, in switch order.
enum View { MAP, ELEVATION, PREVIEW }

## Labels of the views' switch buttons, in View order.
const LABELS := ["Map", "Elevation", "3D preview"]
## Padding round the switch row, pixels.
const SWITCH_PADDING := 8

## The top-down map, given by the editor window.
var map: Control
## The side-on Elevation view (T-052).
var elevation: Control = ElevationView.new()
## The 3D preview.
var preview: SubViewportContainer = PreviewView.new()
var map_button := Button.new()
var elevation_button := Button.new()
var preview_button := Button.new()
## The view showing.
var current: View = View.MAP


## Builds the area round the editor's map view.
func setup(map_view: Control) -> void:
	map = map_view
	add_theme_constant_override("separation", 0)
	add_child(_switch_row())
	for view in views():
		view.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		view.size_flags_vertical = Control.SIZE_EXPAND_FILL
		add_child(view)
	show_view(View.MAP)


## The views, in View order.
func views() -> Array[Control]:
	return [map, elevation, preview]


## The switch buttons, in View order.
func buttons() -> Array[Button]:
	return [map_button, elevation_button, preview_button]


## The row of toggle buttons; exactly one is pressed.
func _switch_row() -> Control:
	var group := ButtonGroup.new()
	var row := HBoxContainer.new()
	for which: int in View.values():
		var button: Button = buttons()[which]
		button.text = LABELS[which]
		button.toggle_mode = true
		button.button_group = group
		button.pressed.connect(show_view.bind(which))
		row.add_child(button)
	var margin := MarginContainer.new()
	for side in ["left", "right", "top", "bottom"]:
		margin.add_theme_constant_override("margin_" + side, SWITCH_PADDING)
	margin.add_child(row)
	return margin


## Shows view `which` and presses its button; the shown view takes keyboard focus.
func show_view(which: View) -> void:
	current = which
	for k: int in View.values():
		views()[k].visible = k == which
		buttons()[k].set_pressed_no_signal(k == which)
	if which != View.MAP:
		views()[which].grab_focus.call_deferred()


## Shows the 3D preview (true) or the map (false).
func show_preview(on: bool) -> void:
	show_view(View.PREVIEW if on else View.MAP)


## Passes the track to the Elevation view and the preview, which redraw now or when next shown.
func show_session(session: TrackSession) -> void:
	elevation.show_session(session)
	preview.show_session(session)

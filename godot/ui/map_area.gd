## The middle of the editor window: the top-down map, the side-on Elevation view
## and the 3D preview, one showing at a time. The view column (ui/shell/view_column.gd)
## and View menu switch between them. The map stays the home base; the other views
## redraw from the same TrackSession.
extends VBoxContainer

## The view showing changed (by `show_view`), so switches can show it.
signal view_changed(which: int)

const PreviewView := preload("res://ui/preview3d/preview_view.gd")
const ElevationView := preload("res://ui/elevation/elevation_view.gd")

## The views, in switch order.
enum View { MAP, ELEVATION, PREVIEW }

## Names of the views, in View order.
const LABELS := ["Map", "Elevation", "3D preview"]

## The top-down map, given by the editor window.
var map: Control
## The side-on Elevation view (T-052).
var elevation: Control = ElevationView.new()
## The 3D preview.
var preview: SubViewportContainer = PreviewView.new()
## The view showing.
var current: View = View.MAP


## Builds the area round the editor's map view.
func setup(map_view: Control) -> void:
	map = map_view
	add_theme_constant_override("separation", 0)
	for view in views():
		view.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		view.size_flags_vertical = Control.SIZE_EXPAND_FILL
		add_child(view)
	show_view(View.MAP)


## The views, in View order.
func views() -> Array[Control]:
	return [map, elevation, preview]


## Shows view `which` and reports it; the shown view takes keyboard focus.
func show_view(which: View) -> void:
	current = which
	for k: int in View.values():
		views()[k].visible = k == which
	if which != View.MAP:
		views()[which].grab_focus.call_deferred()
	view_changed.emit(which)


## Shows the 3D preview (true) or the map (false).
func show_preview(on: bool) -> void:
	show_view(View.PREVIEW if on else View.MAP)


## Passes the track to the Elevation view and the preview, which redraw now or when next shown.
func show_session(session: TrackSession) -> void:
	elevation.show_session(session)
	preview.show_session(session)

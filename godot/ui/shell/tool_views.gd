## Which view (Map, Elevation or 3D preview) each tool needs, and the rules that keep
## the view steady when tools change (U-35): opening a tool never changes the view
## unless the tool cannot work in it; the tool then takes its preferred view, and the
## view the user was in comes back when the tool closes or another tool replaces it.
## Choosing a view yourself always wins and cancels that return. A tool's preferred
## view is remembered in the preferences (and set on the Preferences > Editor page).
extends RefCounted

const MapArea := preload("res://ui/map_area.gd")
const Preferences := preload("res://ui/preferences.gd")

## The views a tool works in when it is not listed in `SUPPORTED`: the map only.
const DEFAULT_SUPPORTED := [MapArea.View.MAP]
## The views of tools that work somewhere other than the map only, preferred view first.
## Drivable areas are 2D only (T-131): opening them from the 3D preview or the Elevation
## view brings the map up, and the view you left comes back when the tool closes. The 3D
## preview still draws the areas, and you may open it by hand while the tool is open.
const SUPPORTED := {
	"elevation": [MapArea.View.ELEVATION, MapArea.View.PREVIEW],
	"areas": [MapArea.View.MAP],
	"terrain": [MapArea.View.MAP, MapArea.View.PREVIEW],
}
## Remembered choices (ui/preferences.gd); null keeps choices for this run only.
var prefs: RefCounted
## The view to go back to when the view a tool switched to is still showing, or -1.
var _return_view := -1
## The view a tool switched to, or -1 when no switch is waiting to be undone.
var _switched_view := -1
## Choices made with no preferences object.
var _session_choices := {}


func _init(preferences: RefCounted = null) -> void:
	prefs = preferences


## The views tool `id` works in (MapArea.View values), its default preference first.
static func supported(id: String) -> Array:
	return SUPPORTED.get(id, DEFAULT_SUPPORTED)


## Whether tool `id` can work in `view`.
static func works_in(id: String, view: int) -> bool:
	return supported(id).has(view)


## The view tool `id` takes when the view showing does not suit it: the remembered
## choice if it still suits the tool, otherwise the tool's default.
func preferred(id: String) -> int:
	var stored: Variant = _stored().get(id, -1)
	if stored is int and works_in(id, stored):
		return stored
	return supported(id)[0]


## Remembers `view` as tool `id`'s preferred view. Ignored if the tool cannot work there.
func set_preferred(id: String, view: int) -> void:
	if not works_in(id, view):
		return
	var choices := _stored().duplicate()
	choices[id] = view
	_session_choices = choices
	if prefs != null:
		prefs.put_value(Preferences.KEY_TOOL_VIEWS, choices)
		prefs.save_file()


## The view to show when tool `id` opens while `current` is showing. Undoes the switch
## of the tool being replaced first, then keeps `current` if the tool works there.
func on_open(id: String, current: int) -> int:
	current = _undo_switch(current)
	if works_in(id, current):
		return current
	var target := preferred(id)
	_return_view = current
	_switched_view = target
	return target


## The view to show when the open tool closes while `current` is showing: the one the
## tool switched away from, or `current` if the tool switched nothing.
func on_close(current: int) -> int:
	return _undo_switch(current)


## The user picked `view` (View menu, view icons or shortcut) with tool `id` open (""
## for none). It cancels any pending return, and becomes the tool's preferred view
## when the tool works there.
func on_user_view(id: String, view: int) -> void:
	_return_view = -1
	_switched_view = -1
	if id != "":
		set_preferred(id, view)


## Takes back a tool's own view switch: `current` becomes the view before it, if the
## switched-to view is still showing. Either way nothing is left pending.
func _undo_switch(current: int) -> int:
	var result := _return_view if _return_view >= 0 and current == _switched_view else current
	_return_view = -1
	_switched_view = -1
	return result


## The stored choices (tool id to view), a copy.
func _stored() -> Dictionary:
	if prefs == null:
		return _session_choices
	var stored: Variant = prefs.get_value(Preferences.KEY_TOOL_VIEWS, {})
	return (stored as Dictionary).duplicate() if stored is Dictionary else {}

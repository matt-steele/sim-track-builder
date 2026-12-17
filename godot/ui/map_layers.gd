## Which feature layers the map draws (U-14). Kerbs, walls, tree bands, structures, terrain points, drivable
## areas, the racing line, the pit lane and sector lines can each be switched off from
## the Layers popover or the View menu, so the whole track can be judged in one view or
## a busy one decluttered. All are on by default. A layer whose tool is open is always
## drawn, whatever its switch says, so editing never works on something invisible.
## The choice is remembered in the preferences (null keeps it for this run only).
extends RefCounted

const Preferences := preload("res://ui/preferences.gd")

## Some layer's switch changed (or all were reset).
signal changed

## Layer ids, in the order the popover lists them.
const KERBS := "kerbs"
const WALLS := "walls"
const TREES := "trees"
const STRUCTURES := "structures"
const TERRAIN := "terrain"
const AREAS := "areas"
const RACING_LINE := "racing_line"
const PIT_LANE := "pit_lane"
const SECTOR_LINES := "sector_lines"
const IDS := [KERBS, WALLS, TREES, STRUCTURES, TERRAIN, AREAS, RACING_LINE, PIT_LANE, SECTOR_LINES]
## What the popover and the View menu call each layer, in IDS order.
const LABELS := ["Kerbs", "Walls", "Trees", "Structures", "Land terrain", "Drivable areas", "Racing line", "Pit lane", "Sector lines"]
## Whether a layer is drawn when nothing was chosen: all of them.
const DEFAULT_VISIBLE := true

## Remembered choices (ui/preferences.gd), or null.
var prefs: RefCounted
## Layer id to whether it is drawn; an id not in here takes DEFAULT_VISIBLE.
var _shown := {}


func _init(preferences: RefCounted = null) -> void:
	prefs = preferences
	if prefs == null:
		return
	var stored: Variant = prefs.get_value(Preferences.KEY_MAP_LAYERS, {})
	if stored is Dictionary:
		for id: String in IDS:
			if stored.has(id):
				_shown[id] = bool(stored[id])


## The label of layer `id`, or the id itself if there is no such layer.
static func label_of(id: String) -> String:
	var index := IDS.find(id)
	return id if index < 0 else LABELS[index]


## Whether layer `id` is switched on.
func is_on(id: String) -> bool:
	return _shown.get(id, DEFAULT_VISIBLE)


## Whether layer `id` is drawn now: switched on, or its tool is open (`editing`).
func is_drawn(id: String, editing := false) -> bool:
	return editing or is_on(id)


## Switches layer `id` on or off, remembers it and reports it. Unknown ids and no-ops do nothing.
func set_on(id: String, on: bool) -> void:
	if not IDS.has(id) or is_on(id) == on:
		return
	_shown[id] = on
	_store()
	changed.emit()


## Switches every layer on.
func show_all() -> void:
	for id: String in IDS:
		_shown[id] = true
	_store()
	changed.emit()


## How many layers are switched off.
func hidden_count() -> int:
	var count := 0
	for id: String in IDS:
		if not is_on(id):
			count += 1
	return count


## Writes the choices to the preferences, if there are any.
func _store() -> void:
	if prefs == null:
		return
	prefs.put_value(Preferences.KEY_MAP_LAYERS, _shown.duplicate())
	prefs.save_file()

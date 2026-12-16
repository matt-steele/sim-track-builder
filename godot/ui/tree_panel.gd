## The Trees card (T-043): turn tree editing on (bands show their trees and end
## handles on the map and can be dragged), add a tree band with two clicks beside the
## road (where it starts, then where it ends), and pick a band from the list. The
## selected band's side, rules, species mix and seed are edited in the inspector
## (tree_inspector.gd).
extends "res://ui/panel.gd"

## Words shown in the card.
const ADD_TEXT := "Add tree band"
const FIRST_TEXT := "Click beside the road where it starts"
const SECOND_TEXT := "Click where it ends"
const NONE_TEXT := "No tree bands"
const COUNT_TEXT := "%d tree bands"
const ROW_TEXT := "%d · %s · %.0f m"
const BROKEN_ROW_TEXT := "%d · does not fit"
const HINT_TEXT := "A band starts 15 m from the road on the side of your first click; hold Shift to start it as far out as that click. Trees keep clear of the road, drivable areas and walls, and follow the road when it changes. Drag a band's end handles along the road."

var state_label := Label.new()
var edit_toggle := CheckButton.new()
var add_button := Button.new()
var band_list := VBoxContainer.new()
var hint := Label.new()
## The selected band's id, or empty.
var selected_band := ""
## Where the band being added starts (map metres), once the first click is in.
var first_point := Vector2.ZERO
var has_first_point := false


func _build() -> void:
	add_child(heading("Trees"))
	reserve_lines(state_label)
	add_child(state_label)
	edit_toggle.text = "Edit trees"
	edit_toggle.toggled.connect(func(on: bool) -> void: set_editing(on))
	add_child(edit_toggle)
	add_button.toggle_mode = true
	add_button.text = ADD_TEXT
	add_button.toggled.connect(func(_on: bool) -> void: _cancel_add_point())
	add_child(add_button)
	add_child(band_list)
	hint.text = HINT_TEXT
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	add_child(hint)


## Whether bands show their trees and handles on the map, and can be dragged.
func editing() -> bool:
	return edit_toggle.button_pressed


## Whether the next map clicks add a band.
func adding() -> bool:
	return editing() and add_button.button_pressed


## Turns tree editing on or off; turning it off drops the selection and any pending add.
func set_editing(on: bool) -> void:
	edit_toggle.set_pressed_no_signal(on)
	if not on:
		selected_band = ""
		add_button.set_pressed_no_signal(false)
	_cancel_add_point()


## Forgets a half-placed band and refreshes.
func _cancel_add_point() -> void:
	has_first_point = false
	selection_changed.emit()


## Selects band `id`.
func select_band(id: String) -> void:
	selected_band = id
	selection_changed.emit()


## Drops the selection (when something else on the map is picked).
func clear_selection() -> void:
	selected_band = ""


## A map click while adding: the first marks the start, the second adds the band,
## selects it and ends adding. The band starts the default gap from the road, or as
## far as the first click with `free_gap` (Shift held).
func tapped(at: Vector2, free_gap := Input.is_key_pressed(KEY_SHIFT)) -> bool:
	if not has_first_point:
		first_point = at
		has_first_point = true
		selection_changed.emit()
		return true
	has_first_point = false
	var result: Dictionary = session.add_tree_band_between(first_point, at, free_gap)
	if result["id"] == "":
		return report(result["error"])
	selected_band = result["id"]
	add_button.set_pressed_no_signal(false)
	return report("")


## Drags band end `handle` (`t1/start`) to the road beside map position `at`.
func move_handle(handle: String, at: Vector2) -> bool:
	return report(session.move_tree_handle(handle, at))


## Removes the selected band.
func remove_selected() -> bool:
	var id := selected_band
	selected_band = ""
	return report(session.remove_tree_band(id))


## The selected band as TrackSession.tree_bands() gives it, or empty.
func selected_view(bands: Array) -> Dictionary:
	for band: Dictionary in bands:
		if band["id"] == selected_band:
			return band
	return {}


func refresh() -> void:
	# A band that is gone (removed or undone) cannot stay selected.
	var bands: Array = session.tree_bands()
	if selected_view(bands).is_empty():
		selected_band = ""
	state_label.text = NONE_TEXT if bands.is_empty() else COUNT_TEXT % bands.size()
	add_button.disabled = not editing()
	if not adding():
		add_button.text = ADD_TEXT
	else:
		add_button.text = SECOND_TEXT if has_first_point else FIRST_TEXT
	_show_list(bands)


## The list row for `band`.
static func row_text(band: Dictionary) -> String:
	if band["error"] != "":
		return BROKEN_ROW_TEXT % band["number"]
	return Units.convert_text(ROW_TEXT % [band["number"], band["side"], band["length"]])


## Rebuilds the band list: one button per band, the selected one pressed.
func _show_list(bands: Array) -> void:
	for child in band_list.get_children():
		band_list.remove_child(child)
		child.queue_free()
	for band: Dictionary in bands:
		var button := Button.new()
		button.toggle_mode = true
		button.alignment = HORIZONTAL_ALIGNMENT_LEFT
		button.text = row_text(band)
		button.tooltip_text = band["error"]
		button.set_pressed_no_signal(band["id"] == selected_band)
		var id: String = band["id"]
		button.pressed.connect(func() -> void: select_band(id))
		band_list.add_child(button)

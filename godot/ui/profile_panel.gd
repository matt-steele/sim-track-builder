## The Road profile card: turn slice editing on (slices show as bars on the map and
## the road is shaded by its fall), add a slice where the road is next clicked, pick
## the default profile used where there are no slices, and pick a slice from the list.
## The selected slice's cross-section is edited in the inspector (profile_inspector.gd).
## Bar drags on the map come here as edits too.
extends "res://ui/panel.gd"

const EditTable := preload("res://ui/edit_table.gd")

## Words shown in the card.
const ADD_TEXT := "Add slice"
const ADDING_TEXT := "Click the road on the map"
const NONE_TEXT := "No slices: the whole road uses the default profile"
const COUNT_TEXT := "%d profile slices"
const ROW_TEXT := "%d · %s"
const DISTANCE_TITLE := "Distance"
const EDITED_NAME := "Custom"
const HINT_TEXT := "Click the road to add a slice. Drag a slice's bar along the road (or use the slider in its card) to slide it, and right-click a bar to remove it. The road blends smoothly from one slice to the next. Blue shading falls left, orange falls right."
const MISS_TEXT := "Click on the road to add a slice."

var state_label := Label.new()
var edit_toggle := CheckButton.new()
var add_button := Button.new()
var default_option := OptionButton.new()
var table: VBoxContainer = EditTable.new()
var hint := Label.new()
## The selected slice's id, or empty.
var selected_slice := ""


func _build() -> void:
	add_child(heading("Road profile"))
	reserve_lines(state_label)
	add_child(state_label)
	edit_toggle.text = "Edit slices"
	edit_toggle.toggled.connect(func(on: bool) -> void: set_editing(on))
	add_child(edit_toggle)
	add_button.toggle_mode = true
	add_button.text = ADD_TEXT
	add_button.toggled.connect(func(_on: bool) -> void: selection_changed.emit())
	add_child(add_button)
	var row := HBoxContainer.new()
	var label := Label.new()
	label.text = "Default profile"
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(label)
	for preset_label in TrackSession.profile_preset_labels():
		default_option.add_item(preset_label)
	default_option.item_selected.connect(set_default)
	row.add_child(default_option)
	add_child(row)
	table.column_titles = PackedStringArray([DISTANCE_TITLE])
	table.row_selected.connect(select_slice)
	table.cell_edited.connect(func(id: String, _column: int, value_m: float) -> void: move_slice_to_s(id, value_m))
	add_child(table)
	hint.text = HINT_TEXT
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	add_child(hint)


## Whether the slices are shown and editable on the map.
func editing() -> bool:
	return edit_toggle.button_pressed


## Whether the next road click on the map adds a slice.
func adding() -> bool:
	return editing() and add_button.button_pressed


## Turns slice editing on or off; turning it off drops the selection and any pending add.
func set_editing(on: bool) -> void:
	edit_toggle.set_pressed_no_signal(on)
	if not on:
		selected_slice = ""
		add_button.set_pressed_no_signal(false)
	selection_changed.emit()


## Selects slice `id`.
func select_slice(id: String) -> void:
	selected_slice = id
	selection_changed.emit()


## Drops the selection (when something else on the map is picked).
func clear_selection() -> void:
	selected_slice = ""


## Adds a slice where map position `at` is within `grace_m` of the road, selects it
## and ends adding. A miss says so only while the Add slice button is armed; a plain
## click on the background just does nothing.
func add_slice(at: Vector2, grace_m: float) -> bool:
	var id: String = session.add_profile_slice_at(at, grace_m)
	if id == "":
		return report(MISS_TEXT) if adding() else false
	selected_slice = id
	add_button.set_pressed_no_signal(false)
	return report("")


## Slides slice `id` to the road under map position `at`.
func move_slice(id: String, at: Vector2) -> bool:
	return report(session.move_profile_slice(id, at))


## Slides slice `id` to plan distance `s_m` along the lap (the card's slider).
func move_slice_to_s(id: String, s_m: float) -> bool:
	return report(session.move_profile_slice_to_s(id, s_m))


## Selects slice `id` and removes it (a right-click on its bar).
func remove_slice(id: String) -> bool:
	selected_slice = id
	return remove_selected()


## The lap's length, metres (the slider's far end).
func lap_length() -> float:
	var section: PackedVector4Array = session.elevation_section(2)
	return section[section.size() - 1].x if section.size() > 1 else 0.0


## Removes the selected slice.
func remove_selected() -> bool:
	var id := selected_slice
	selected_slice = ""
	return report(session.remove_profile_slice(id))


## Sets the default profile to the `index`-th preset.
func set_default(index: int) -> bool:
	return report(session.set_default_profile(TrackSession.profile_preset_ids()[index]))


## The display name of a slice: its preset's label, or "Custom" for edited points.
static func slice_name(slice: Dictionary) -> String:
	var index := TrackSession.profile_preset_ids().find(slice["preset"])
	return EDITED_NAME if index < 0 else TrackSession.profile_preset_labels()[index]


## The selected slice as TrackSession.profile_slices() gives it, or empty.
func selected_view(slices: Array) -> Dictionary:
	for slice: Dictionary in slices:
		if slice["id"] == selected_slice:
			return slice
	return {}


func refresh() -> void:
	# A slice that is gone (removed or undone) cannot stay selected.
	var slices: Array = session.profile_slices()
	if selected_view(slices).is_empty():
		selected_slice = ""
	state_label.text = NONE_TEXT if slices.is_empty() else COUNT_TEXT % slices.size()
	add_button.disabled = not editing()
	add_button.text = ADDING_TEXT if adding() else ADD_TEXT
	default_option.select(TrackSession.profile_preset_ids().find(session.default_profile()))
	_show_list(slices)


## Shows the slices in the table (a distance box each), the selected one pressed.
func _show_list(slices: Array) -> void:
	table.set_range(0.0, lap_length())
	table.show_rows(slices.map(func(slice: Dictionary) -> Dictionary:
		return {
			"id": slice["id"],
			"label": ROW_TEXT % [slice["number"], slice_name(slice)],
			"values": [slice["s"]],
			"selected": slice["id"] == selected_slice,
		}))

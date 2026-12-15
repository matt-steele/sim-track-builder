## The Grid and pits card (T-023, SURF-4): the grid's slot count, columns, row style,
## pole side and gaps, and the pit boxes beside the road (count, side, spacing, gap
## from the road edge and first box), on two tabs (U-19). Once the track has a pit lane
## its own card holds the boxes, so the Pit boxes tab only points there (U-20). Every
## label and limit comes from the extension (NFR-18); the map shows the result at the
## start line straight away.
extends "res://ui/panel.gd"

## The Pit lane card was asked for from the Pit boxes tab.
signal pit_lane_requested

const FieldGroup := preload("res://ui/field_group.gd")

## Setting groups, as TrackSession.grid_settings() names them.
const GRID_GROUP := "grid"
const PITS_GROUP := "pits"
## Words shown in the card.
const HINT_TEXT := "Export places as many slots and boxes as the start straight holds, up to these counts. The map shows them at the start line."
const EDIT_TEXT := "Edit single slots and boxes"
const ADD_SLOT_TEXT := "Add slot"
const ADD_BOX_TEXT := "Add box"
const ADDING_TEXT := "Click the map to place it"
const REMOVE_TEXT := "Remove"
const RESET_TEXT := "Put back"
const SELECTED_TEXT := "%s %d selected"
const EDIT_HINT_TEXT := "Drag a slot or box to move it. Removing one renumbers the rest. Slots and boxes still shrink to fit the start straight."
## Marker kinds, as TrackSession.move_grid_marker() names them.
const SLOT_KIND := "slot"
const BOX_KIND := "box"
const LANE_TEXT := "This track's pit lane has its own boxes, set in the Pit lane card; these box settings apply only without one."
const LANE_LINK_TEXT := "Open the Pit lane card"
## The tabs, in order: the grid settings and the pit box settings.
const TABS := ["Grid", "Pit boxes"]
const GRID_TAB := 0
const PITS_TAB := 1

var tab_bar := TabBar.new()
## What each tab shows: the grid settings, and the pit box settings with the lane note.
var grid_box := VBoxContainer.new()
var pits_box := VBoxContainer.new()
var grid_fields: VBoxContainer = FieldGroup.new()
var pit_fields: VBoxContainer = FieldGroup.new()
var lane_note := Label.new()
var lane_link := Button.new()
var hint := Label.new()
var edit_toggle := CheckButton.new()
var add_slot_button := Button.new()
var add_box_button := Button.new()
var selected_label := Label.new()
var remove_button := Button.new()
var reset_button := Button.new()
## The selected marker's kind (`slot` or `box`) and number, or an empty kind.
var selected_kind := ""
var selected_index := -1


func _build() -> void:
	add_child(heading("Grid and pits"))
	for name: String in TABS:
		tab_bar.add_tab(name)
	tab_bar.tab_changed.connect(show_tab)
	add_child(tab_bar)
	grid_fields.changed.connect(set_setting)
	grid_box.add_child(grid_fields)
	add_child(grid_box)
	lane_note.text = LANE_TEXT
	_mute(lane_note)
	pits_box.add_child(lane_note)
	lane_link.text = LANE_LINK_TEXT
	lane_link.pressed.connect(pit_lane_requested.emit)
	pits_box.add_child(lane_link)
	pit_fields.changed.connect(set_setting)
	pits_box.add_child(pit_fields)
	add_child(pits_box)
	hint.text = HINT_TEXT
	_mute(hint)
	add_child(hint)
	_build_marker_editing()
	show_tab(GRID_TAB)


## Shows tab `index`: the grid settings and Add slot, or the pit box settings and Add box.
func show_tab(index: int) -> void:
	tab_bar.current_tab = index
	grid_box.visible = index == GRID_TAB
	pits_box.visible = index == PITS_TAB
	add_slot_button.visible = index == GRID_TAB
	add_box_button.visible = index == PITS_TAB


## Builds the controls for editing single slots and boxes on the map (T-090).
func _build_marker_editing() -> void:
	edit_toggle.text = EDIT_TEXT
	edit_toggle.toggled.connect(func(on: bool) -> void: set_editing(on))
	add_child(edit_toggle)
	for pair: Array in [[add_slot_button, ADD_SLOT_TEXT, add_box_button], [add_box_button, ADD_BOX_TEXT, add_slot_button]]:
		var button: Button = pair[0]
		var other: Button = pair[2]
		button.toggle_mode = true
		button.text = pair[1]
		button.toggled.connect(func(on: bool) -> void:
			if on:
				other.set_pressed_no_signal(false)
			selection_changed.emit())
		add_child(button)
	_mute(selected_label)
	add_child(selected_label)
	remove_button.text = REMOVE_TEXT
	remove_button.pressed.connect(remove_selected)
	add_child(remove_button)
	reset_button.text = RESET_TEXT
	reset_button.pressed.connect(reset_selected)
	add_child(reset_button)


## Shows the design's current settings, and the pit lane note when a lane holds the boxes.
func refresh() -> void:
	grid_fields.show_fields(session.grid_settings(GRID_GROUP))
	pit_fields.show_fields(session.grid_settings(PITS_GROUP))
	# A pit lane holds the boxes itself: the box settings give way to a link to its card.
	var on_lane: bool = session.grid_pits_on_lane()
	lane_note.visible = on_lane
	lane_link.visible = on_lane
	pit_fields.visible = not on_lane
	_refresh_marker_editing()


## Sets grid setting `field_name` to `value` (one undo step per setting).
func set_setting(field_name: String, value: Variant) -> bool:
	return report(session.set_grid_setting(field_name, value))


## Makes `label` wrap and use the muted text colour.
static func _mute(label: Label) -> void:
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)


## Whether single slots and boxes can be picked and dragged on the map.
func editing() -> bool:
	return edit_toggle.button_pressed


## The kind the next map click adds (`slot` or `box`), or an empty string.
func adding_kind() -> String:
	if not editing():
		return ""
	if add_slot_button.button_pressed:
		return SLOT_KIND
	return BOX_KIND if add_box_button.button_pressed else ""


## Turns marker editing on or off; turning it off drops the selection and any pending add.
func set_editing(on: bool) -> void:
	edit_toggle.set_pressed_no_signal(on)
	if not on:
		clear_selection()
		add_slot_button.set_pressed_no_signal(false)
		add_box_button.set_pressed_no_signal(false)
	selection_changed.emit()


## Selects slot or box `index` of `kind`.
func select_marker(kind: String, index: int) -> void:
	selected_kind = kind
	selected_index = index
	selection_changed.emit()


## Drops the selection (when something else on the map is picked).
func clear_selection() -> void:
	selected_kind = ""
	selected_index = -1


## Moves slot or box `index` of `kind` to map position `at` (a drag).
func move_marker(kind: String, index: int, at: Vector2) -> bool:
	return report(session.move_grid_marker(kind, index, at))


## Adds a slot or box (the pending kind) at map position `at`, selects it and ends adding.
func add_marker(at: Vector2) -> bool:
	var kind := adding_kind()
	add_slot_button.set_pressed_no_signal(false)
	add_box_button.set_pressed_no_signal(false)
	var error: String = session.add_grid_marker(kind, at)
	if error == "":
		var markers: Array = session.start_view()["slots" if kind == SLOT_KIND else "boxes"]
		selected_kind = kind
		selected_index = markers.size() - 1
	return report(error)


## Removes the selected slot or box; the later ones move up a number.
func remove_selected() -> bool:
	var kind := selected_kind
	var index := selected_index
	clear_selection()
	return report(session.remove_grid_marker(kind, index))


## Puts the selected slot or box back where the design places it.
func reset_selected() -> bool:
	return report(session.reset_grid_marker(selected_kind, selected_index))


## Enables the editing buttons that apply and drops a selection that no longer exists.
func _refresh_marker_editing() -> void:
	var start: Dictionary = session.start_view()
	var count := 0
	if selected_kind != "" and not start.is_empty():
		count = start["slots" if selected_kind == SLOT_KIND else "boxes"].size()
	if selected_index >= count:
		clear_selection()
	var on_lane: bool = session.grid_pits_on_lane()
	add_slot_button.disabled = not editing() or start.is_empty()
	add_box_button.disabled = not editing() or start.is_empty() or on_lane
	for button: Button in [add_slot_button, add_box_button]:
		if button.disabled:
			button.set_pressed_no_signal(false)
	add_slot_button.text = ADDING_TEXT if adding_kind() == SLOT_KIND else ADD_SLOT_TEXT
	add_box_button.text = ADDING_TEXT if adding_kind() == BOX_KIND else ADD_BOX_TEXT
	var selected := selected_kind != ""
	selected_label.visible = editing()
	selected_label.text = SELECTED_TEXT % [selected_kind.capitalize(), selected_index] if selected else EDIT_HINT_TEXT
	remove_button.disabled = not selected
	reset_button.disabled = not selected

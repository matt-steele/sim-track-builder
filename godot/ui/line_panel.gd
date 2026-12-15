## The racing line card (LINE-3, LINE-5): turn point editing on, add an entry, apex or
## exit point where the road is next clicked, remove the selected point, or reset the
## line to the generated widest-arc line. Drags in the view come here as edits too.
extends "res://ui/panel.gd"

const LineView := preload("res://ui/line_view.gd")

## Words shown in the card.
const HINT_TEXT := "Drag a point to move it along and across the road. Points stay between their neighbours."
const ADD_TEXT := "Add point"
const ADDING_TEXT := "Click the road to place it"
const STATE_EDITED := "Edited by hand"
const STATE_DEFAULT := "Generated widest-arc line"
## The legend under the point buttons: each kind of point in its map colour (U-18).
const LEGEND_KINDS := ["entry", "apex", "exit"]
const LEGEND_DOT := "● %s"
## How close to the line a new point snaps onto it, metres.
const SNAP_M := 4.0

var state_label := Label.new()
var edit_toggle := CheckButton.new()
var kind_choice := OptionButton.new()
var add_button := Button.new()
var remove_button := Button.new()
var reset_button := Button.new()
var hint := Label.new()
## The selected point's id, or empty.
var selected_point := ""


func _build() -> void:
	add_child(heading("Racing line"))
	reserve_lines(state_label)
	add_child(state_label)
	edit_toggle.text = "Edit points"
	edit_toggle.toggled.connect(func(_on: bool) -> void: set_editing(_on))
	add_child(edit_toggle)
	var add_row := HBoxContainer.new()
	for kind in TrackSession.line_kind_names():
		kind_choice.add_item(kind.capitalize())
	add_row.add_child(kind_choice)
	add_button.toggle_mode = true
	add_button.text = ADD_TEXT
	add_button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	add_button.toggled.connect(func(_on: bool) -> void: selection_changed.emit())
	add_row.add_child(add_button)
	add_child(add_row)
	add_child(_legend())
	remove_button.text = "Remove point"
	remove_button.pressed.connect(remove_selected)
	add_child(remove_button)
	reset_button.text = "Reset line"
	reset_button.pressed.connect(reset_line)
	add_child(reset_button)
	hint.text = HINT_TEXT
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	add_child(hint)


## A row naming each kind of point beside a dot in its colour on the map.
func _legend() -> HBoxContainer:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", EditorTheme.SPACING_SECTION)
	for kind: String in LEGEND_KINDS:
		var label := Label.new()
		label.text = LEGEND_DOT % kind.capitalize()
		label.add_theme_color_override("font_color", LineView.kind_colour(kind))
		row.add_child(label)
	return row


## Whether the points are shown and editable.
func editing() -> bool:
	return edit_toggle.button_pressed


## Whether the next road click adds a point.
func adding() -> bool:
	return editing() and add_button.button_pressed


## Turns point editing on or off; turning it off drops the selection and any pending add.
func set_editing(on: bool) -> void:
	edit_toggle.set_pressed_no_signal(on)
	if not on:
		selected_point = ""
		add_button.set_pressed_no_signal(false)
	selection_changed.emit()


## Selects point `id`.
func select_point(id: String) -> void:
	selected_point = id
	selection_changed.emit()


## Drags point `id` to map position `at`.
func move_point(id: String, at: Vector2) -> bool:
	return report(session.move_line_point(id, at))


## Adds a point of the chosen kind where the road was clicked, and selects it.
func add_point(at: Vector2) -> bool:
	var kind: String = TrackSession.line_kind_names()[kind_choice.selected]
	var result: Dictionary = session.add_line_point(at, SNAP_M, kind)
	add_button.set_pressed_no_signal(false)
	if result["error"] == "":
		selected_point = result["id"]
	return report(result["error"])


## Removes the selected point.
func remove_selected() -> bool:
	var id := selected_point
	selected_point = ""
	return report(session.remove_line_point(id))


## Puts the racing line back to the generated line.
func reset_line() -> bool:
	selected_point = ""
	return report(session.reset_line())


func refresh() -> void:
	# A point that is gone (removed, reset or undone) cannot stay selected.
	if not session.line_handles().any(func(p: Dictionary) -> bool: return p["id"] == selected_point):
		selected_point = ""
	var edited: bool = session.line_edited()
	state_label.text = STATE_EDITED if edited else STATE_DEFAULT
	add_button.disabled = not editing()
	add_button.text = ADDING_TEXT if adding() else ADD_TEXT
	kind_choice.disabled = not editing()
	remove_button.disabled = selected_point == ""
	reset_button.disabled = not edited

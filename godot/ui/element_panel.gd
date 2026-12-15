## The selected element's attributes (TRK-2 to TRK-5): its type, then one control
## per field as the extension describes them, and an automatic-length switch for
## straights and chicanes, and on straights a switch that makes it the start/finish
## straight (T-073). Every change goes straight to the session, so the
## preview and export update live.
extends "res://ui/panel.gd"

const FieldRow := preload("res://ui/field_row.gd")

## The element type that can hold the start/finish (the grid needs a straight).
const START_KIND := "straight"
## TrackSession's index for "no element": automatic start/finish placement.
const NO_ELEMENT := -1

var title := Label.new()
var kind := OptionButton.new()
var auto_length := CheckBox.new()
var start_here := CheckBox.new()
var fields_box := VBoxContainer.new()
## The field rows now shown, by field name.
var rows := {}
## What the rows were built for: the element index, its type and its field names.
var _built_for := []


func _build() -> void:
	title.theme_type_variation = EditorTheme.HEADING_VARIATION
	add_child(title)
	for name in TrackSession.kind_names():
		kind.add_item(name.capitalize())
	kind.item_selected.connect(func(i: int) -> void: change_kind(i))
	add_child(kind)
	add_child(fields_box)
	auto_length.text = "Automatic length"
	auto_length.toggled.connect(set_auto_length)
	add_child(auto_length)
	start_here.text = "Start/finish here"
	start_here.tooltip_text = "Put the start line and grid on this straight; drag the checkered line on the map to move it."
	start_here.toggled.connect(set_start_here)
	add_child(start_here)


## Changes the selected element to the `kind_index`-th type.
func change_kind(kind_index: int) -> bool:
	return report(session.change_kind(session.selected(), TrackSession.kind_names()[kind_index]))


## Sets one field of the selected element.
func set_field(field_name: String, value: Variant) -> bool:
	return report(session.set_field(session.selected(), field_name, value))


## Makes the selected element's length automatic, or fixes it at its current length.
func set_auto_length(on: bool) -> bool:
	var field: String = TrackSession.length_field()
	var value: Variant = null
	if not on:
		value = rows[field].number.value if rows.has(field) else null
	return report(session.set_field(session.selected(), field, value))


## Makes the selected straight the start/finish (`on`), or goes back to automatic placement.
func set_start_here(on: bool) -> bool:
	return report(session.set_start_element(session.selected() if on else NO_ELEMENT))


## Rebuilds the field rows for the element now selected.
func _rebuild(fields: Array) -> void:
	for child in fields_box.get_children():
		child.queue_free()
	rows.clear()
	for field: Dictionary in fields:
		var row: VBoxContainer = FieldRow.new()
		row.configure(field)
		row.changed.connect(set_field)
		fields_box.add_child(row)
		rows[field["name"]] = row


func refresh() -> void:
	var at: int = session.selected()
	visible = at >= 0
	if at < 0:
		_built_for = []
		return
	var fields: Array = session.fields(at)
	var names := fields.map(func(f: Dictionary) -> String: return f["name"])
	var key := [at, session.kind_name(at), names]
	# Rows are rebuilt only when the element or its type changes, so a slider being dragged survives.
	if key != _built_for:
		_rebuild(fields)
		_built_for = key
	else:
		for field: Dictionary in fields:
			rows[field["name"]].update(field)
	title.text = ("Element %d" % (at + 1)).to_upper()
	kind.select(TrackSession.kind_names().find(session.kind_name(at)))
	auto_length.visible = rows.has(TrackSession.length_field())
	auto_length.set_pressed_no_signal(session.length_is_auto(at))
	start_here.visible = session.kind_name(at) == START_KIND
	start_here.set_pressed_no_signal(session.start_element() == at)

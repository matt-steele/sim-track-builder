## The pit selection's card in the inspector (T-039): for a body element its type and
## fields; for the entry or exit merge its settings (which side of the track it joins,
## its taper) and a reset for its blend curve; for a blend point a remove button; for
## the body's start a hint. The selection itself lives in the pit panel.
extends "res://ui/panel.gd"

const FieldGroup := preload("res://ui/field_group.gd")

## Handle ids TrackSession uses for the merges and the body's start.
const ENTRY_ID := "entry"
const EXIT_ID := "exit"
const BODY_ID := "body"
## What the card shows, from the pit selection.
enum Mode { NONE, ELEMENT, MERGE, BLEND, BODY }
## Titles and hints for each kind of selection.
const ELEMENT_TITLE := "Pit element %d"
const MERGE_TITLES := {"entry": "Pit entry", "exit": "Pit exit"}
## The handles where a road meets the pit area (T-135), each showing its merge's settings.
const AREA_ENDS := {"entry_area": "entry", "exit_area": "exit"}
const BLEND_TITLE := "Blend point"
const BODY_TITLE := "Pit lane start"
const MERGE_HINT := "Drag the merge along the track; it stays on its side. Drag it past the far edge of the road, or pick the other side above, to cross over or under the track (export needs elevation for that)."
const BLEND_HINT := "Drag the point to reshape the curve. Delete removes it."
const BODY_HINT := "Drag to slide the lane along the track and toward or away from it. Its other settings are in the Pit lane card."
const ELEMENT_HINT := "The lane's body is built from these elements, like the track."

var title := Label.new()
var kind := OptionButton.new()
var fields: VBoxContainer = FieldGroup.new()
var reset_button := Button.new()
var remove_button := Button.new()
var hint := Label.new()
## The pit panel that holds the selection; set before `setup`.
var pit_panel: VBoxContainer


func _build() -> void:
	title.theme_type_variation = EditorTheme.HEADING_VARIATION
	add_child(title)
	for name in TrackSession.kind_names():
		kind.add_item(name.capitalize())
	kind.item_selected.connect(change_kind)
	add_child(kind)
	fields.changed.connect(set_value)
	add_child(fields)
	reset_button.text = "Reset curve"
	reset_button.pressed.connect(reset_curve)
	add_child(reset_button)
	remove_button.pressed.connect(remove_selected)
	add_child(remove_button)
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	add_child(hint)


## What the pit selection is.
func mode() -> Mode:
	if pit_panel.selected_element != pit_panel.NO_ELEMENT:
		return Mode.ELEMENT
	var id: String = pit_panel.selected_handle
	if MERGE_TITLES.has(id) or AREA_ENDS.has(id):
		return Mode.MERGE
	if id == BODY_ID:
		return Mode.BODY
	return Mode.NONE if id == "" else Mode.BLEND


## The pit end of the selection: the merge itself, or the blend a blend point is on.
func selected_end() -> String:
	var id: String = pit_panel.selected_handle
	if AREA_ENDS.has(id):
		return AREA_ENDS[id]
	return id if MERGE_TITLES.has(id) else pit_panel.blend_end(id)


## Changes the selected body element to the `kind_index`-th type.
func change_kind(kind_index: int) -> bool:
	return report(session.change_pit_kind(pit_panel.selected_element, TrackSession.kind_names()[kind_index]))


## Sets field `field_name` of the selection: a body element's field or a merge setting's path.
func set_value(field_name: String, value: Variant) -> bool:
	if mode() == Mode.ELEMENT:
		return report(session.set_pit_field(pit_panel.selected_element, field_name, value))
	return report(session.set_pit_setting(field_name, value))


## Puts the selected merge's (or blend point's) blend curve back to its default.
func reset_curve() -> bool:
	var end := selected_end()
	# Resetting drops the curve's blend points, so a selected one goes too.
	if mode() == Mode.BLEND:
		pit_panel.clear_selection()
	return report(session.reset_blend(end))


## Removes the selected body element or blend point (through the pit panel, which owns the selection).
func remove_selected() -> bool:
	return pit_panel.remove_selected()


func refresh() -> void:
	var current := mode()
	visible = current != Mode.NONE
	kind.visible = current == Mode.ELEMENT
	reset_button.visible = current == Mode.MERGE or current == Mode.BLEND
	remove_button.visible = current == Mode.ELEMENT or current == Mode.BLEND
	match current:
		Mode.ELEMENT:
			_show_element(pit_panel.selected_element)
		Mode.MERGE:
			_show(MERGE_TITLES[selected_end()], merge_hint(selected_end()), session.pit_settings(selected_end()), selected_end())
		Mode.BLEND:
			_show(BLEND_TITLE, BLEND_HINT, [], null)
			remove_button.text = "Remove point"
			remove_button.disabled = false
		Mode.BODY:
			_show(BODY_TITLE, BODY_HINT, [], null)
		_:
			fields.clear()


## The hint for merge `end`: where it joins the track (element and metres), then how to move it.
func merge_hint(end: String) -> String:
	var place: String = session.pit_merge_place(end)
	return MERGE_HINT if place == "" else place + "\n" + MERGE_HINT


## Shows a body element: its type and fields.
func _show_element(index: int) -> void:
	var kind_name: String = session.pit_element_kinds()[index]
	_show(ELEMENT_TITLE % (index + 1), ELEMENT_HINT, session.pit_element_fields(index), [index, kind_name])
	kind.select(TrackSession.kind_names().find(kind_name))
	remove_button.text = "Remove element"
	# The lane's body needs at least one element.
	remove_button.disabled = session.pit_element_kinds().size() <= 1


## Shows a title, a hint and the given fields (rebuilt when `key` changes).
func _show(heading_text: String, hint_text: String, field_list: Array, key: Variant) -> void:
	title.text = heading_text.to_upper()
	hint.text = hint_text
	fields.show_fields(field_list, key)

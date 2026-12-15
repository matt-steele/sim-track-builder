## The drivable area selection's card in the inspector (ground model G 4/5). For an
## area: its name, surface, layer and point count, why it does not build if it does
## not, and a remove button. For a boundary point: where it sits (the element beside
## it, distance along the lap and out from the edge, the baseline bank there), its
## default height, the out-from-edge and height offset fields, its final height, and
## reset and remove buttons. For an anchor: where it sits and its height (the road
## edge's). The selection itself lives in the drivable areas panel.
extends "res://ui/panel.gd"

const FieldGroup := preload("res://ui/field_group.gd")

## What the card shows, from the selection.
enum Mode { NONE, AREA, POINT, ANCHOR }
## Handle kinds as TrackSession names them.
const KIND_POINT := "point"
const KIND_ANCHOR := "anchor"
## Field name of a point's height offset, as TrackSession.runoff_point_fields gives it.
const HEIGHT_OFFSET_FIELD := "heightOffsetM"
## Words shown in the card.
const POINT_TITLE := "%s, point %d"
const ANCHOR_TITLES := {"start": "%s, start", "end": "%s, end"}
const POINT_NOTE := "The default height carries the elevation baseline's bank at the nearest edge outward, ignoring the road profile. The offset raises or lowers the point from there."
const ANCHOR_NOTE := "Drag along the road edge to slide it. An anchor always sits on the road, so its height is the road edge's."
const AREA_NOTE := "Select a point on the map to edit it. Up and Down in the Drivable areas card restack overlapping areas: the top one's surface wins."
const BROKEN_TEXT := "Does not build: %s"

var title := Label.new()
var subtitle := Label.new()
var name_edit := LineEdit.new()
var facts := GridContainer.new()
var fields: VBoxContainer = FieldGroup.new()
var final_height := Label.new()
var error_label := Label.new()
var reset_button := Button.new()
var remove_button := Button.new()
var note := Label.new()
## The drivable areas panel that holds the selection; set before `setup`.
var runoff_panel: VBoxContainer


func _build() -> void:
	title.theme_type_variation = EditorTheme.HEADING_VARIATION
	subtitle.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	name_edit.text_submitted.connect(rename)
	facts.columns = 2
	fields.changed.connect(set_value)
	for label in [error_label, note]:
		label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	error_label.add_theme_color_override("font_color", EditorTheme.COLOUR_ERROR)
	note.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	reset_button.text = "Reset to default"
	reset_button.pressed.connect(reset_height)
	remove_button.pressed.connect(func() -> void: runoff_panel.remove_selected())
	var buttons := HBoxContainer.new()
	buttons.add_child(reset_button)
	buttons.add_child(remove_button)
	for control in [title, subtitle, name_edit, facts, fields, final_height, error_label, buttons, note]:
		add_child(control)


## What the selection is.
func mode() -> Mode:
	if runoff_panel.selected_area == "":
		return Mode.NONE
	var id: String = runoff_panel.selected_handle
	if id == "":
		return Mode.AREA
	return Mode.POINT if runoff_panel.is_point(id) else Mode.ANCHOR


## Renames the selected area.
func rename(text: String) -> bool:
	return report(session.rename_runoff_area(runoff_panel.selected_area, text))


## Sets field `field_name` of the selection: the area's surface, or a point's offset or height.
func set_value(field_name: String, value: Variant) -> bool:
	if mode() == Mode.AREA:
		return report(session.set_runoff_area_field(runoff_panel.selected_area, field_name, value))
	return report(session.set_runoff_point_field(runoff_panel.selected_handle, field_name, value))


## Puts the selected point back to its default height.
func reset_height() -> bool:
	return report(session.set_runoff_point_field(runoff_panel.selected_handle, HEIGHT_OFFSET_FIELD, 0.0))


## Metres to one decimal place, as the facts show them.
static func metres(value: float) -> String:
	return Units.length(value)


## The facts about a point or anchor, as `[label, value]` pairs.
static func handle_facts(info: Dictionary) -> Array:
	var rows := [
		["Nearest edge", "%s, %s" % [info["element"], info["side"]]],
		["Along the lap", Units.length(info["along_m"], 0)],
	]
	if info["kind"] == KIND_POINT:
		rows.append(["Out from the edge", metres(info["out_m"])])
		rows.append(["Baseline bank there", "%.1f°" % info["bank_deg"]])
		rows.append(["Default height", Units.length(info["default_height_m"], 2)])
	else:
		rows.append(["Height", "road edge, %.2f m" % info["height_m"]])
	return rows


func refresh() -> void:
	var current := mode()
	visible = current != Mode.NONE
	name_edit.visible = current == Mode.AREA
	final_height.visible = current == Mode.POINT
	reset_button.visible = current == Mode.POINT
	remove_button.visible = current != Mode.ANCHOR
	error_label.visible = false
	match current:
		Mode.AREA:
			_show_area()
		Mode.POINT, Mode.ANCHOR:
			_show_handle(session.runoff_handle_info(runoff_panel.selected_handle))
		_:
			fields.clear()


## Shows the selected area: name, surface, layer, point count and any reason it does not build.
func _show_area() -> void:
	var id: String = runoff_panel.selected_area
	for view: Dictionary in session.runoff_views():
		if view["id"] != id:
			continue
		title.text = view["name"].to_upper()
		subtitle.text = "Drivable area · layer %d" % view["layer"]
		if not name_edit.has_focus():
			name_edit.text = view["name"]
		_show_facts([["Boundary points", str(view["knots"].size() - 2)]])
		error_label.text = BROKEN_TEXT % view["error"]
		error_label.visible = view["error"] != ""
	fields.show_fields(session.runoff_area_fields(id), id)
	remove_button.text = "Remove area"
	note.text = AREA_NOTE


## Shows a point or anchor from its TrackSession.runoff_handle_info().
func _show_handle(info: Dictionary) -> void:
	if info.is_empty():
		fields.clear()
		return
	var is_point: bool = info["kind"] == KIND_POINT
	if is_point:
		title.text = (POINT_TITLE % [info["area_name"], int(info["part"]) + 1]).to_upper()
	else:
		title.text = (ANCHOR_TITLES[info["part"]] % info["area_name"]).to_upper()
	subtitle.text = ("Boundary point · %s" if is_point else "Anchor on the road edge · %s") % info["surface_label"]
	_show_facts(handle_facts(info))
	var id: String = runoff_panel.selected_handle
	fields.show_fields(session.runoff_point_fields(id) if is_point else [], id)
	final_height.text = "Final height: %s" % Units.length(info["height_m"], 2)
	remove_button.text = "Remove point"
	note.text = POINT_NOTE if is_point else ANCHOR_NOTE


## Replaces the facts grid with `rows` of `[label, value]`.
func _show_facts(rows: Array) -> void:
	for child in facts.get_children():
		facts.remove_child(child)
		child.queue_free()
	for row: Array in rows:
		var key := Label.new()
		key.text = row[0]
		key.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
		key.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		var value := Label.new()
		value.text = row[1]
		value.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
		facts.add_child(key)
		facts.add_child(value)

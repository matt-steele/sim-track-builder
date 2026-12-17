## The selected structure's card in the inspector (T-047): what it stands in for, where
## it is, and its turn and size. The selection itself lives in the Structures card.
## Names and ranges come from the core (NFR-18).
extends "res://ui/panel.gd"

const UnitSpin := preload("res://ui/unit_spin.gd")

## Words shown in the card.
const TITLE_TEXT := "Structure %d"
const WHERE_TEXT := "At %.0f m %s, %.0f m %s"
const HINT_TEXT := "A plain stand-in. Its kind is the tag the Blender polish stage reads to build a detailed model in its place. Turn is clockwise on the map; width runs along the front. Cars collide with it unless you switch that off. Drag it on the map to move it. Delete removes it."
## Each number's label, whether it is a length (shown in the user's units) and its step,
## by the core's name (TrackSession.structure_field_names()).
const FIELDS := {
	"rotationDeg": {"label": "Turn (°)", "length": false, "step": 1.0},
	"widthM": {"label": "Width", "length": true, "step": 0.5},
	"depthM": {"label": "Depth", "length": true, "step": 0.5},
	"heightM": {"label": "Height", "length": true, "step": 0.5},
}

var title := Label.new()
var where_label := Label.new()
var kind_picker := OptionButton.new()
## Number name to its box.
var spins := {}
## Whether cars collide with the structure.
var collides_box := CheckBox.new()
## Whether the structure stands on the road surface (a bridge deck, the pit road).
var on_road_box := CheckBox.new()
var remove_button := Button.new()
var hint := Label.new()
## The Structures card that holds the selection; set before `setup`.
var structure_panel: VBoxContainer


func _build() -> void:
	title.theme_type_variation = EditorTheme.HEADING_VARIATION
	add_child(title)
	add_child(where_label)
	for label: String in TrackSession.structure_kind_labels():
		kind_picker.add_item(label)
	kind_picker.item_selected.connect(set_kind)
	add_child(kind_picker)
	for field: String in TrackSession.structure_field_names():
		add_child(_field_row(field))
	collides_box.text = "Cars collide with it"
	collides_box.toggled.connect(set_collides)
	add_child(collides_box)
	on_road_box.text = "Stands on the road or bridge deck"
	on_road_box.toggled.connect(set_on_road)
	add_child(on_road_box)
	remove_button.text = "Remove structure"
	remove_button.pressed.connect(func() -> void: structure_panel.remove_selected())
	add_child(remove_button)
	hint.text = HINT_TEXT
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	add_child(hint)


## The number box row for `field`, with the core's range.
func _field_row(field: String) -> HBoxContainer:
	var info: Dictionary = FIELDS.get(field, {"label": field, "length": false, "step": 1.0})
	var range_of: Vector2 = TrackSession.structure_field_range(field)
	var spin: SpinBox
	if info["length"]:
		spin = UnitSpin.new()
		spin.set_metric_range(range_of.x, range_of.y, info["step"])
		spin.metric_changed.connect(func(v: float) -> void: set_number(field, v))
	else:
		spin = SpinBox.new()
		spin.min_value = range_of.x
		spin.max_value = range_of.y
		spin.step = info["step"]
		spin.value_changed.connect(func(v: float) -> void: set_number(field, v))
	spins[field] = spin
	var row := HBoxContainer.new()
	var label := Label.new()
	label.text = info["label"]
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(label)
	row.add_child(spin)
	return row


## The selected structure's id, or empty.
func structure_id() -> String:
	return structure_panel.selected_structure


## Sets number `field` of the selected structure.
func set_number(field: String, value: float) -> bool:
	return report(session.set_structure_number(structure_id(), field, value))


## Changes the selected structure to the kind at picker index `index`.
func set_kind(index: int) -> bool:
	return report(session.set_structure_kind(structure_id(), TrackSession.structure_kind_names()[index]))


## Sets whether cars collide with the selected structure.
func set_collides(on: bool) -> bool:
	return report(session.set_structure_collides(structure_id(), on))


## Sets whether the selected structure stands on the road surface, a bridge deck or the
## pit road, instead of the lowest ground under it.
func set_on_road(on: bool) -> bool:
	return report(session.set_structure_on_road(structure_id(), on))


func refresh() -> void:
	# Shown only while a structure is selected.
	var structure: Dictionary = structure_panel.selected_view(session.structures())
	visible = not structure.is_empty()
	if structure.is_empty():
		return
	title.text = TITLE_TEXT % structure["number"]
	where_label.text = where_text(structure["at"])
	kind_picker.select(TrackSession.structure_kind_names().find(structure["kind"]))
	collides_box.set_pressed_no_signal(structure["collides"])
	on_road_box.set_pressed_no_signal(structure["onRoad"])
	for field: String in spins:
		var spin: SpinBox = spins[field]
		if spin.has_method("show_metric"):
			spin.show_metric(structure[field])
		else:
			spin.set_value_no_signal(structure[field])


## Where map position `at` is, in words: metres east or west, and south or north (map Y is south).
static func where_text(at: Vector2) -> String:
	var east_west := "east" if at.x >= 0.0 else "west"
	var south_north := "south" if at.y >= 0.0 else "north"
	return Units.convert_text(WHERE_TEXT % [absf(at.x), east_west, absf(at.y), south_north])

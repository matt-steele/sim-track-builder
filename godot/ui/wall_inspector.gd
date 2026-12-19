## The selected wall's card in the inspector (T-022): its kind, side, height and gap
## from the road, its length, why it does not fit (if it does not), and a button to
## remove it. The selection itself lives in the Walls card. Ranges come from the
## core (NFR-18).
extends "res://ui/panel.gd"

const UnitSpin := preload("res://ui/unit_spin.gd")

## Words shown in the card.
const TITLE_TEXT := "Wall %d"
const LENGTH_TEXT := "%s long"
const HINT_TEXT := "The gap is from the road edge to the wall's face. Changing the kind resets the height to that kind's usual one. Delete removes the wall."
## The sides, as the core names them, and their words.
const SIDES := ["left", "right"]
const SIDE_LABELS := ["Left of the road", "Right of the road"]
## Steps of the height and gap boxes, metres.
const HEIGHT_STEP_M := 0.05
const OFFSET_STEP_M := 0.1

var title := Label.new()
var length_label := Label.new()
var error_label := Label.new()
var kind_picker := OptionButton.new()
var side_picker := OptionButton.new()
var height_spin: SpinBox = UnitSpin.new()
var offset_spin: SpinBox = UnitSpin.new()
## The gap's row, which a wall drawn on the map hides (it is not beside the road).
var offset_row: HBoxContainer
var remove_button := Button.new()
var hint := Label.new()
## The Walls card that holds the selection; set before `setup`.
var wall_panel: VBoxContainer


func _build() -> void:
	title.theme_type_variation = EditorTheme.HEADING_VARIATION
	add_child(title)
	add_child(length_label)
	error_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	error_label.add_theme_color_override("font_color", EditorTheme.COLOUR_ERROR)
	add_child(error_label)
	for label in TrackSession.wall_kind_labels():
		kind_picker.add_item(label)
	kind_picker.item_selected.connect(set_kind)
	add_child(kind_picker)
	for label: String in SIDE_LABELS:
		side_picker.add_item(label)
	side_picker.item_selected.connect(set_side)
	add_child(side_picker)
	add_child(_row("Height", height_spin, TrackSession.wall_min_height(), TrackSession.wall_max_height(), HEIGHT_STEP_M, set_height))
	offset_row = _row("Gap from road", offset_spin, 0.0, TrackSession.wall_max_offset(), OFFSET_STEP_M, set_gap)
	add_child(offset_row)
	remove_button.text = "Remove wall"
	remove_button.pressed.connect(func() -> void: wall_panel.remove_selected())
	add_child(remove_button)
	hint.text = HINT_TEXT
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	add_child(hint)


## A labelled number box from `low` to `high` in `step`s that calls `apply` on change.
static func _row(text: String, spin: SpinBox, low: float, high: float, step: float, apply: Callable) -> HBoxContainer:
	var row := HBoxContainer.new()
	var label := Label.new()
	label.text = text
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(label)
	spin.set_metric_range(low, high, step)
	spin.metric_changed.connect(apply)
	row.add_child(spin)
	return row


## The selected wall's id, or empty.
func wall_id() -> String:
	return wall_panel.selected_wall


## Changes the selected wall to the `index`-th kind.
func set_kind(index: int) -> bool:
	return report(session.set_wall_kind(wall_id(), TrackSession.wall_kind_names()[index]))


## Moves the selected wall to the `index`-th side.
func set_side(index: int) -> bool:
	return report(session.set_wall_side(wall_id(), SIDES[index]))


## Sets the selected wall's height, metres.
func set_height(value: float) -> bool:
	return report(session.set_wall_height(wall_id(), value))


## Sets the selected wall's gap from the road, metres.
func set_gap(value: float) -> bool:
	return report(session.set_wall_offset(wall_id(), value))


func refresh() -> void:
	# Shown only while a wall is selected.
	var wall: Dictionary = wall_panel.selected_view(session.walls())
	visible = not wall.is_empty()
	if wall.is_empty():
		return
	title.text = TITLE_TEXT % wall["number"]
	length_label.text = LENGTH_TEXT % Units.length(wall["length"], 0)
	error_label.text = wall["error"]
	error_label.visible = wall["error"] != ""
	kind_picker.select(Array(TrackSession.wall_kind_names()).find(wall["kind"]))
	# A wall drawn on the map is not beside the road, so it has no side or gap.
	var free: bool = wall.get("free", false)
	side_picker.visible = not free
	offset_row.visible = not free
	side_picker.select(SIDES.find(wall["side"]))
	height_spin.show_metric(wall["height"])
	offset_spin.show_metric(wall["offset"])

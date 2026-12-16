## The selected kerb's card in the inspector (T-020): its side, profile, width and
## height, its length, and a button to remove it. The selection itself lives in the
## Kerbs card. Ranges and profile names come from the core (NFR-18).
extends "res://ui/panel.gd"

const UnitSpin := preload("res://ui/unit_spin.gd")

## Words shown in the card.
const TITLE_TEXT := "Kerb %d"
const LENGTH_TEXT := "%s long"
const HINT_TEXT := "Width is measured out from the road edge: a kerb lies off the track, and drivable areas start past it. Height is the top of its profile above the ground; the ends taper in width and height. Delete removes the kerb."
## The sides, in the order the side menu lists them, and their labels.
const SIDES := ["left", "right"]
const SIDE_LABELS := ["Left edge", "Right edge"]
## Steps of the width and height boxes, metres.
const WIDTH_STEP_M := 0.05
const HEIGHT_STEP_M := 0.005

var title := Label.new()
var length_label := Label.new()
var side_menu := OptionButton.new()
var profile_menu := OptionButton.new()
var width_spin: SpinBox = UnitSpin.new()
var height_spin: SpinBox = UnitSpin.new()
var remove_button := Button.new()
var hint := Label.new()
## The Kerbs card that holds the selection; set before `setup`.
var kerb_panel: VBoxContainer


func _build() -> void:
	title.theme_type_variation = EditorTheme.HEADING_VARIATION
	add_child(title)
	add_child(length_label)
	add_child(_menu_row("Side", side_menu, SIDE_LABELS, func(i: int) -> void: set_side(SIDES[i])))
	var profiles := TrackSession.kerb_profiles()
	add_child(_menu_row("Profile", profile_menu, TrackSession.kerb_profile_labels(), func(i: int) -> void: set_profile(profiles[i])))
	add_child(_spin_row("Width", width_spin, TrackSession.kerb_min_width(), TrackSession.kerb_max_width(), WIDTH_STEP_M, set_width))
	add_child(_spin_row("Height", height_spin, 0.0, TrackSession.kerb_max_height(), HEIGHT_STEP_M, set_height))
	remove_button.text = "Remove kerb"
	remove_button.pressed.connect(func() -> void: kerb_panel.remove_selected())
	add_child(remove_button)
	hint.text = HINT_TEXT
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	add_child(hint)


## A labelled row holding `control`.
static func _labelled(text: String, control: Control) -> HBoxContainer:
	var row := HBoxContainer.new()
	var label := Label.new()
	label.text = text
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(label)
	row.add_child(control)
	return row


## A labelled menu of `items` that calls `apply` with the chosen index.
static func _menu_row(text: String, menu: OptionButton, items: Array, apply: Callable) -> HBoxContainer:
	for item in items:
		menu.add_item(item)
	menu.item_selected.connect(apply)
	return _labelled(text, menu)


## A labelled number box from `low` to `high` in `step`s that calls `apply` on change.
static func _spin_row(text: String, spin: SpinBox, low: float, high: float, step: float, apply: Callable) -> HBoxContainer:
	spin.set_metric_range(low, high, step)
	spin.metric_changed.connect(apply)
	return _labelled(text, spin)


## The selected kerb's id, or empty.
func kerb_id() -> String:
	return kerb_panel.selected_kerb


## Moves the selected kerb to edge `side` (`left` or `right`).
func set_side(side: String) -> bool:
	return report(session.set_kerb_side(kerb_id(), side))


## Sets the selected kerb's profile by save name.
func set_profile(profile: String) -> bool:
	return report(session.set_kerb_profile(kerb_id(), profile))


## Sets the selected kerb's width, metres.
func set_width(value: float) -> bool:
	return report(session.set_kerb_width(kerb_id(), value))


## Sets the selected kerb's height, metres.
func set_height(value: float) -> bool:
	return report(session.set_kerb_height(kerb_id(), value))


func refresh() -> void:
	# Shown only while a kerb is selected.
	var kerb: Dictionary = kerb_panel.selected_view(session.kerbs())
	visible = not kerb.is_empty()
	if kerb.is_empty():
		return
	title.text = TITLE_TEXT % kerb["number"]
	length_label.text = LENGTH_TEXT % Units.length(kerb["length"])
	side_menu.select(SIDES.find(kerb["side"]))
	profile_menu.select(Array(TrackSession.kerb_profiles()).find(kerb["profile"]))
	width_spin.show_metric(kerb["width"])
	height_spin.show_metric(kerb["height"])

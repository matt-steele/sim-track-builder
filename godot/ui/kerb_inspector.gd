## The selected kerb's card in the inspector (T-020): its side, profile, width and
## height, its length, and a button to remove it. The selection itself lives in the
## Kerbs card. Ranges and profile names come from the core (NFR-18).
extends "res://ui/panel.gd"

const UnitSpin := preload("res://ui/unit_spin.gd")
const ProfileEditor := preload("res://ui/kerb_profile_editor.gd")
const UserPresetsRow := preload("res://ui/user_presets_row.gd")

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
## Steps of the rib and colour band boxes, metres.
const RIB_STEP_M := 0.005
const BAND_STEP_M := 0.05
## Words for the ribs and colours controls.
const PROFILE_HINT := "Drag a point to shape the kerb's depth; click to add one, right-click to remove it. Both edges stay level with the ground."
const RIBBED_TEXT := "Ribbed"
const COLOURS_TEXT := "Colours"
const ADD_COLOUR_TEXT := "Add colour"
const REMOVE_COLOUR_TEXT := "Remove colour"
const DEFAULT_COLOURS_TEXT := "Red and white"

var title := Label.new()
var length_label := Label.new()
var side_menu := OptionButton.new()
var profile_menu := OptionButton.new()
var width_spin: SpinBox = UnitSpin.new()
var height_spin: SpinBox = UnitSpin.new()
var profile_editor: Control = ProfileEditor.new()
var ribbed_check := CheckBox.new()
var rib_height_spin: SpinBox = UnitSpin.new()
var rib_width_spin: SpinBox = UnitSpin.new()
var rib_spacing_spin: SpinBox = UnitSpin.new()
var colour_row := HBoxContainer.new()
var add_colour_button := Button.new()
var remove_colour_button := Button.new()
var default_colours_button := Button.new()
var band_spin: SpinBox = UnitSpin.new()
## The user's saved kerb looks: pick one to apply it, or save this kerb's.
var presets_row: VBoxContainer = UserPresetsRow.new()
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
	var limits := TrackSession.kerb_limits()
	profile_editor.max_points = limits["points"]
	profile_editor.points_changed.connect(set_points)
	add_child(profile_editor)
	_build_ribs(limits)
	_build_colours(limits)
	_build_user_presets()
	remove_button.text = "Remove kerb"
	remove_button.pressed.connect(func() -> void: kerb_panel.remove_selected())
	add_child(remove_button)
	hint.text = HINT_TEXT
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	add_child(hint)


## The "My presets" control: saved kerb looks kept in the user's preset file.
func _build_user_presets() -> void:
	presets_row.names_fn = func() -> PackedStringArray: return session.user_kerb_presets()
	presets_row.save_fn = func(preset_name: String) -> String: return session.save_user_kerb_preset(kerb_id(), preset_name)
	presets_row.apply_fn = func(preset_name: String) -> String: return session.apply_user_kerb_preset(kerb_id(), preset_name)
	presets_row.delete_fn = func(preset_name: String) -> String: return session.delete_user_kerb_preset(preset_name)
	presets_row.finished.connect(func(error: String) -> void: report(error))
	presets_row.build()
	add_child(presets_row)


## The ribs controls: a tick box and the height, width and spacing of a rib.
func _build_ribs(limits: Dictionary) -> void:
	ribbed_check.text = RIBBED_TEXT
	ribbed_check.toggled.connect(func(_on: bool) -> void: set_ribs())
	add_child(ribbed_check)
	var spins := [["Rib height", rib_height_spin, "rib_height"], ["Rib width", rib_width_spin, "rib_width"], ["Rib spacing", rib_spacing_spin, "rib_spacing"]]
	for row in spins:
		var range: Vector2 = limits[row[2]]
		add_child(_spin_row(row[0], row[1], range.x, range.y, RIB_STEP_M, func(_v: float) -> void: set_ribs()))


## The colours controls: a button for each colour, add and remove, the band length.
func _build_colours(limits: Dictionary) -> void:
	add_child(_labelled(COLOURS_TEXT, colour_row))
	add_colour_button.text = ADD_COLOUR_TEXT
	add_colour_button.pressed.connect(add_colour)
	remove_colour_button.text = REMOVE_COLOUR_TEXT
	remove_colour_button.pressed.connect(remove_colour)
	default_colours_button.text = DEFAULT_COLOURS_TEXT
	default_colours_button.pressed.connect(reset_colours)
	var buttons := HBoxContainer.new()
	for button in [add_colour_button, remove_colour_button, default_colours_button]:
		buttons.add_child(button)
	add_child(buttons)
	var band: Vector2 = limits["band"]
	add_child(_spin_row("Colour band length", band_spin, band.x, band.y, BAND_STEP_M, func(_v: float) -> void: set_colours(_colours())))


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


## Sets the points of the selected kerb's profile (it becomes custom).
func set_points(points: PackedVector2Array) -> bool:
	return report(session.set_kerb_points(kerb_id(), points))


## Applies the ribs controls to the selected kerb: ribs when ticked, none when not.
func set_ribs() -> bool:
	return report(session.set_kerb_ribs(kerb_id(), ribbed_check.button_pressed, rib_height_spin.metric_value(), rib_width_spin.metric_value(), rib_spacing_spin.metric_value()))


## Gives the selected kerb these colours and the band length from the box.
func set_colours(colours: PackedColorArray) -> bool:
	return report(session.set_kerb_colours(kerb_id(), colours, band_spin.metric_value()))


## The colours the buttons show now.
func _colours() -> PackedColorArray:
	var colours := PackedColorArray()
	for button in colour_row.get_children():
		colours.append(button.color)
	return colours


## Adds a colour (a copy of the last) to the pattern, within the core's limit.
func add_colour() -> bool:
	var colours := _colours()
	if colours.size() >= int(TrackSession.kerb_limits()["colours"].y):
		return false
	colours.append(colours[colours.size() - 1])
	return set_colours(colours)


## Takes the last colour off the pattern, down to the core's least.
func remove_colour() -> bool:
	var colours := _colours()
	if colours.size() <= int(TrackSession.kerb_limits()["colours"].x):
		return false
	colours.remove_at(colours.size() - 1)
	return set_colours(colours)


## Puts the default red and white back.
func reset_colours() -> bool:
	return set_colours(PackedColorArray())


## One button per colour, rebuilt when the count changes and otherwise just set.
func _show_colours(colours: PackedColorArray) -> void:
	while colour_row.get_child_count() > colours.size():
		var gone := colour_row.get_child(colour_row.get_child_count() - 1)
		colour_row.remove_child(gone)
		gone.queue_free()
	while colour_row.get_child_count() < colours.size():
		var button := ColorPickerButton.new()
		button.custom_minimum_size = Vector2(32.0, 0.0)
		button.edit_alpha = false
		button.color_changed.connect(func(_c: Color) -> void: set_colours(_colours()))
		colour_row.add_child(button)
	for i in colours.size():
		colour_row.get_child(i).color = colours[i]


func refresh() -> void:
	# Shown only while a kerb is selected.
	var kerb: Dictionary = kerb_panel.selected_view(session.kerbs())
	visible = not kerb.is_empty()
	if kerb.is_empty():
		return
	presets_row.refresh()
	title.text = TITLE_TEXT % kerb["number"]
	length_label.text = LENGTH_TEXT % Units.length(kerb["length"])
	side_menu.select(SIDES.find(kerb["side"]))
	profile_menu.select(Array(TrackSession.kerb_profiles()).find(kerb["profile"]))
	width_spin.show_metric(kerb["width"])
	height_spin.show_metric(kerb["height"])
	profile_editor.show_points(kerb["points"])
	ribbed_check.set_pressed_no_signal(kerb["ribbed"])
	for pair in [[rib_height_spin, "rib_height"], [rib_width_spin, "rib_width"], [rib_spacing_spin, "rib_spacing"]]:
		pair[0].show_metric(kerb[pair[1]])
		pair[0].editable = kerb["ribbed"]
	_show_colours(kerb["colours"])
	band_spin.show_metric(kerb["band"])

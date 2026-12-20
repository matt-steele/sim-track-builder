## The 3D preview's small options row (U-23): a Relief switch (hillshade, tint and
## contours), the height exaggeration choice and the Sky button. It only reports choices; the preview
## view applies them.
extends HBoxContainer

## The Relief switch changed.
signal relief_changed(on: bool)
## The Sky button was switched: show or hide the Sky card.
signal sky_toggled(on: bool)
## A terrain field overlay was chosen: its kind name, or "" for none.
signal field_overlay_changed(kind: String)
## A new height exaggeration was chosen; `factor` is the vertical scale (1 is true height).
signal exaggeration_changed(factor: float)

const Relief := preload("res://ui/preview3d/relief.gd")

## Row inset from the corner, pixels.
const INSET_PX := 8.0
const RELIEF_TEXT := "Relief"
const EXAGGERATION_TEXT := "Height"
const RELIEF_TIP := "Shade the ground and draw contour lines so hills show up."
const FIELDS_TEXT := "Fields"
const FIELDS_OFF_TEXT := "Off"
const FIELDS_TIP := "Colour the ground by a terrain map that decides where plants grow: wetness or sun."
const SKY_TEXT := "Sky"
const SKY_TIP := "Set the place, date, time and weather: the sun, sky, clouds and shadows follow."
const EXAGGERATION_TIP := "Stretch heights up to see small hills. The track data is not changed."

var relief_box := CheckBox.new()
var exaggeration_box := OptionButton.new()
var sky_button := Button.new()
var fields_box := OptionButton.new()
## The overlay kind names, in menu order after "Off" (from the core).
var field_kinds: PackedStringArray = TrackSession.terrain_field_kinds()


func _init() -> void:
	set_anchors_preset(Control.PRESET_BOTTOM_LEFT)
	grow_vertical = Control.GROW_DIRECTION_BEGIN
	offset_left = INSET_PX
	offset_bottom = -INSET_PX
	relief_box.text = RELIEF_TEXT
	relief_box.tooltip_text = RELIEF_TIP
	relief_box.button_pressed = Relief.DEFAULT_RELIEF
	relief_box.toggled.connect(func(on: bool) -> void: relief_changed.emit(on))
	add_child(relief_box)
	var label := Label.new()
	label.text = EXAGGERATION_TEXT
	add_child(label)
	for i in Relief.EXAGGERATIONS.size():
		exaggeration_box.add_item(Relief.exaggeration_label(i))
	exaggeration_box.tooltip_text = EXAGGERATION_TIP
	exaggeration_box.item_selected.connect(func(i: int) -> void: exaggeration_changed.emit(Relief.exaggeration_at(i)))
	add_child(exaggeration_box)
	var fields_label := Label.new()
	fields_label.text = FIELDS_TEXT
	add_child(fields_label)
	fields_box.add_item(FIELDS_OFF_TEXT)
	for kind in field_kinds:
		fields_box.add_item(kind.capitalize())
	fields_box.tooltip_text = FIELDS_TIP
	fields_box.item_selected.connect(func(i: int) -> void: field_overlay_changed.emit("" if i == 0 else field_kinds[i - 1]))
	add_child(fields_box)
	sky_button.text = SKY_TEXT
	sky_button.tooltip_text = SKY_TIP
	sky_button.toggle_mode = true
	sky_button.focus_mode = Control.FOCUS_NONE
	sky_button.toggled.connect(func(on: bool) -> void: sky_toggled.emit(on))
	add_child(sky_button)

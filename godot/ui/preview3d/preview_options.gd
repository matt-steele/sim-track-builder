## The 3D preview's small options row (U-23): a Relief switch (hillshade, tint and
## contours) and the height exaggeration choice. It only reports choices; the preview
## view applies them.
extends HBoxContainer

## The Relief switch changed.
signal relief_changed(on: bool)
## The Drive button was pressed: show the track from the driver's seat.
signal drive_requested
## The Sky button was switched: show or hide the Sky card.
signal sky_toggled(on: bool)
## A new height exaggeration was chosen; `factor` is the vertical scale (1 is true height).
signal exaggeration_changed(factor: float)

const Relief := preload("res://ui/preview3d/relief.gd")

## Row inset from the corner, pixels.
const INSET_PX := 8.0
const RELIEF_TEXT := "Relief"
const EXAGGERATION_TEXT := "Height"
const RELIEF_TIP := "Shade the ground and draw contour lines so hills show up."
const SKY_TEXT := "Sky"
const SKY_TIP := "Set the place, date, time and weather: the sun, sky, clouds and shadows follow."
const DRIVE_TEXT := "Drive the line"
const DRIVE_TIP := "See the track from the driver's seat, moving along the racing line. There is no car simulation."
const EXAGGERATION_TIP := "Stretch heights up to see small hills. The track data is not changed."

var relief_box := CheckBox.new()
var exaggeration_box := OptionButton.new()
var drive_button := Button.new()
var sky_button := Button.new()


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
	sky_button.text = SKY_TEXT
	sky_button.tooltip_text = SKY_TIP
	sky_button.toggle_mode = true
	sky_button.focus_mode = Control.FOCUS_NONE
	sky_button.toggled.connect(func(on: bool) -> void: sky_toggled.emit(on))
	add_child(sky_button)
	drive_button.text = DRIVE_TEXT
	drive_button.tooltip_text = DRIVE_TIP
	drive_button.focus_mode = Control.FOCUS_NONE
	drive_button.pressed.connect(func() -> void: drive_requested.emit())
	add_child(drive_button)

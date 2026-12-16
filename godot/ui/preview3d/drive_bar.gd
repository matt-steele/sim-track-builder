## The driver's-eye camera's control bar along the 3D preview's bottom edge (T-045):
## play or pause, a scrub bar along the racing line, a speed setting and Exit. It only
## reports what the user did; `drive_mode.gd` applies it and calls `show_state` to keep
## the bar in step with the camera.
extends PanelContainer

const Units := preload("res://ui/units.gd")
const DriveCamera := preload("res://ui/preview3d/drive_camera.gd")

## The play or pause button was pressed.
signal play_toggled
## The scrub bar was moved to `fraction` (0 to 1) of the line.
signal scrubbed(fraction: float)
## A new speed was chosen, km/h.
signal speed_changed(kmh: float)
## Exit was pressed.
signal exit_requested

const PLAY_TEXT := "Play"
const PAUSE_TEXT := "Pause"
const EXIT_TEXT := "Exit"
const PLAY_TIP := "Play or pause (Space). Up/Right moves forward, Down/Left back; drag to look around; C looks ahead."
const SCRUB_TIP := "Drag to any place along the racing line."
const SPEED_TIP := "How fast the camera moves along the line. There is no car simulation."
const EXIT_TIP := "Back to the orbit camera (Esc)."
const SPEED_LABEL := "Speed"
## Scrub bar resolution and width, and the bar's inset from the bottom edge, pixels.
const SCRUB_STEP := 0.0005
const SCRUB_WIDTH_PX := 360.0
const BOTTOM_INSET_PX := 12.0
## Position readout format: distance along, then the line's length.
## Step of the speed box, in the units it shows, so a typed speed is kept as typed.
const SPEED_BOX_STEP := 1.0
const POSITION_FORMAT := "%s / %s"

var play_button := Button.new()
var scrub := HSlider.new()
var position_label := Label.new()
var speed_box := SpinBox.new()
var exit_button := Button.new()


func _init() -> void:
	set_anchors_preset(Control.PRESET_CENTER_BOTTOM)
	grow_horizontal = Control.GROW_DIRECTION_BOTH
	grow_vertical = Control.GROW_DIRECTION_BEGIN
	offset_bottom = -BOTTOM_INSET_PX
	var row := HBoxContainer.new()
	add_child(row)
	play_button.text = PLAY_TEXT
	play_button.tooltip_text = PLAY_TIP
	play_button.focus_mode = Control.FOCUS_NONE
	play_button.pressed.connect(func() -> void: play_toggled.emit())
	row.add_child(play_button)
	scrub.min_value = 0.0
	scrub.max_value = 1.0
	scrub.step = SCRUB_STEP
	scrub.custom_minimum_size.x = SCRUB_WIDTH_PX
	scrub.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	scrub.tooltip_text = SCRUB_TIP
	scrub.focus_mode = Control.FOCUS_NONE
	scrub.value_changed.connect(func(value: float) -> void: scrubbed.emit(value))
	row.add_child(scrub)
	row.add_child(position_label)
	var speed_title := Label.new()
	speed_title.text = SPEED_LABEL
	row.add_child(speed_title)
	_setup_speed()
	_sync_speed(DriveCamera.DEFAULT_SPEED_KMH)
	row.add_child(speed_box)
	exit_button.text = EXIT_TEXT
	exit_button.tooltip_text = EXIT_TIP
	exit_button.focus_mode = Control.FOCUS_NONE
	exit_button.pressed.connect(func() -> void: exit_requested.emit())
	row.add_child(exit_button)


## Shows `camera`'s place, play state and speed without telling anyone it changed.
func show_state(camera: RefCounted) -> void:
	play_button.text = PAUSE_TEXT if camera.playing else PLAY_TEXT
	scrub.set_value_no_signal(camera.fraction())
	position_label.text = POSITION_FORMAT % [Units.length(camera.s, 0), Units.length(camera.length, 0)]
	_sync_speed(camera.speed_kmh)


## Shows `kmh` in the units now chosen: limits, value and suffix follow the units.
func _sync_speed(kmh: float) -> void:
	var system: Units.System = Units.current
	# Whole numbers at the ends, so the box counts in whole units from its minimum.
	speed_box.min_value = ceilf(Units.to_display(DriveCamera.MIN_SPEED_KMH, "km/h", system))
	speed_box.max_value = floorf(Units.to_display(DriveCamera.MAX_SPEED_KMH, "km/h", system))
	speed_box.step = SPEED_BOX_STEP
	speed_box.suffix = Units.label("km/h", system)
	speed_box.set_value_no_signal(Units.to_display(kmh, "km/h", system))


## Sets up the speed box: its tip, focus and reporting km/h.
func _setup_speed() -> void:
	speed_box.tooltip_text = SPEED_TIP
	speed_box.get_line_edit().focus_mode = Control.FOCUS_CLICK
	speed_box.value_changed.connect(
		func(value: float) -> void: speed_changed.emit(Units.from_display(value, "km/h", Units.current))
	)

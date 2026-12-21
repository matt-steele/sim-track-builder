## The viewer's control panel: time of day, camera choice and playback. Builds the widgets and
## reports what the user did through signals; it holds no scene or camera logic itself.
extends PanelContainer

## The user moved the time-of-day slider to this hour (0 to 24).
signal hour_changed(hour: float)
## The user picked a camera mode (`MODE_FREE` or `MODE_DRIVER`).
signal mode_changed(mode: int)
## The user pressed play or pause.
signal play_toggled
## The user chose the speed at this index of `ViewerPlayback.SPEED_FACTORS`.
signal speed_changed(index: int)
## The user dragged the scrub bar to this share (0 to 1) of the line.
signal scrubbed(share: float)

const ViewerPlayback := preload("res://addons/stbg_viewer/viewer_playback.gd")

## Camera modes, in the order the selector lists them.
const MODE_FREE := 0
const MODE_DRIVER := 1
const MODE_LABELS: Array[String] = ["Free camera", "Driver's eye"]
## Texts shown to the user.
const TIME_LABEL := "Time of day"
const CAMERA_LABEL := "Camera"
const PLAY_TEXT := "Play"
const PAUSE_TEXT := "Pause"
## Slider ranges: hours in a day, and the step of the time slider (a minute).
const HOUR_MAX := 24.0
const HOUR_STEP := 1.0 / 60.0
const SCRUB_STEP := 0.001
## Width of the sliders, in pixels.
const SLIDER_WIDTH := 220.0
## Gap between the panel and the window's edge, in pixels.
const MARGIN_PX := 8

var time_slider: HSlider
var time_text: Label
var mode_box: OptionButton
var play_button: Button
var speed_box: OptionButton
var scrub_slider: HSlider
var progress_text: Label
## The row holding the playback widgets, shown only for the driver's-eye camera.
var playback_row: Control


func _init() -> void:
	# Pin to the top right and fill with the three control groups.
	set_anchors_preset(Control.PRESET_TOP_RIGHT)
	grow_horizontal = Control.GROW_DIRECTION_BEGIN
	position.x -= MARGIN_PX
	position.y += MARGIN_PX
	var box := VBoxContainer.new()
	add_child(box)
	box.add_child(_build_time_row())
	box.add_child(_build_camera_row())
	playback_row = _build_playback_row()
	box.add_child(playback_row)
	set_playback_visible(false)


## Shows `hour` on the slider and its text without sending `hour_changed`.
func show_hour(hour: float) -> void:
	time_slider.set_value_no_signal(hour)
	time_text.text = ViewerPlayback.format_hour(hour)


## Shows the position `share` (0 to 1) and its `text` without sending `scrubbed`.
func show_progress(share: float, text: String) -> void:
	scrub_slider.set_value_no_signal(share)
	progress_text.text = text


## Shows the play button as pause while `playing`.
func show_playing(playing: bool) -> void:
	play_button.text = PAUSE_TEXT if playing else PLAY_TEXT


## Shows the playback row (only the driver's-eye camera uses it).
func set_playback_visible(shown: bool) -> void:
	playback_row.visible = shown


## Enables or disables the driver's-eye choice (a package may have no racing line).
func set_driver_available(available: bool) -> void:
	mode_box.set_item_disabled(MODE_DRIVER, not available)


## Selects `mode` in the camera box without sending `mode_changed`.
func show_mode(mode: int) -> void:
	mode_box.select(mode)


func _build_time_row() -> HBoxContainer:
	var row := HBoxContainer.new()
	row.add_child(_label(TIME_LABEL))
	time_slider = _slider(0.0, HOUR_MAX, HOUR_STEP)
	time_slider.value_changed.connect(_on_hour_changed)
	row.add_child(time_slider)
	time_text = _label("")
	row.add_child(time_text)
	return row


func _build_camera_row() -> HBoxContainer:
	var row := HBoxContainer.new()
	row.add_child(_label(CAMERA_LABEL))
	mode_box = OptionButton.new()
	for text in MODE_LABELS:
		mode_box.add_item(text)
	mode_box.item_selected.connect(func(index: int) -> void: mode_changed.emit(index))
	row.add_child(mode_box)
	return row


func _build_playback_row() -> HBoxContainer:
	var row := HBoxContainer.new()
	play_button = Button.new()
	play_button.text = PLAY_TEXT
	play_button.pressed.connect(func() -> void: play_toggled.emit())
	row.add_child(play_button)
	speed_box = OptionButton.new()
	for index in ViewerPlayback.SPEED_FACTORS.size():
		speed_box.add_item(ViewerPlayback.speed_label(index))
	speed_box.item_selected.connect(func(index: int) -> void: speed_changed.emit(index))
	row.add_child(speed_box)
	scrub_slider = _slider(0.0, 1.0, SCRUB_STEP)
	scrub_slider.value_changed.connect(func(value: float) -> void: scrubbed.emit(value))
	row.add_child(scrub_slider)
	progress_text = _label("")
	row.add_child(progress_text)
	return row


func _on_hour_changed(hour: float) -> void:
	time_text.text = ViewerPlayback.format_hour(hour)
	hour_changed.emit(hour)


## A slider over `low` to `high`, wide enough to scrub with the mouse.
func _slider(low: float, high: float, step: float) -> HSlider:
	var slider := HSlider.new()
	slider.min_value = low
	slider.max_value = high
	slider.step = step
	slider.custom_minimum_size.x = SLIDER_WIDTH
	slider.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	return slider


func _label(text: String) -> Label:
	var label := Label.new()
	label.text = text
	return label

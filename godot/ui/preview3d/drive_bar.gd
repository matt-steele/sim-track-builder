## The driver's-eye camera's control bar along the 3D preview's bottom edge (T-045, STBG-24):
## play or pause, a scrub bar along the route with its markers, a speed setting, a menu
## of routes (racing line, pit lane, pit stop run) and box-to-box jumps. It only
## reports what the user did; `drive_mode.gd` applies it and calls `show_state` to keep
## the bar in step with the camera.
extends PanelContainer

const Units := preload("res://ui/units.gd")
const DriveCamera := preload("res://ui/preview3d/drive_camera.gd")
const PathTicks := preload("res://ui/preview3d/path_ticks.gd")

## The play or pause button was pressed.
signal play_toggled
## A route was chosen from the menu, by its id (`race`, `pit` or `run`).
signal path_selected(id: String)
## A box jump was pressed: to the next box (true) or the one before (false).
signal box_jumped(forward: bool)
## The scrub bar was moved to `fraction` (0 to 1) of the line.
signal scrubbed(fraction: float)
## A new speed was chosen, km/h.
signal speed_changed(kmh: float)

const PLAY_TEXT := "Play"
const PAUSE_TEXT := "Pause"
const PLAY_TIP := "Play or pause (Space). Up/Right moves forward, Down/Left back; drag to look around; C looks ahead."
const SCRUB_TIP := "Drag to any place along the route."
const SPEED_TIP := "How fast the camera moves along the line. There is no car simulation."
const SPEED_LABEL := "Speed"
const PATH_LABEL := "Path"
const PATH_TIP := "Which route the camera rides (P): the racing line, the pit lane, or a whole pit stop."
const PREV_BOX_TEXT := "◀ Box"
const NEXT_BOX_TEXT := "Box ▶"
const BOX_TIP := "Jump to the previous (Shift+B) or next (B) pit box."
## The marker kind that box jumps go to.
const BOX_KIND := "box"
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
var path_menu := OptionButton.new()
var path_title := Label.new()
var prev_box := Button.new()
var next_box := Button.new()
var ticks := PathTicks.new()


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
	# The markers sit in a strip over the scrub bar.
	var scrub_column := VBoxContainer.new()
	scrub_column.add_theme_constant_override("separation", 0)
	scrub_column.add_child(ticks)
	scrub_column.add_child(scrub)
	row.add_child(scrub_column)
	row.add_child(position_label)
	_setup_path_controls(row)
	var speed_title := Label.new()
	speed_title.text = SPEED_LABEL
	row.add_child(speed_title)
	_setup_speed()
	_sync_speed(DriveCamera.DEFAULT_SPEED_KMH)
	row.add_child(speed_box)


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


## Lists the routes the track offers (`kinds`, each `{id, label}`) with `current` chosen,
## without telling anyone. The menu hides when there is only one route.
func show_paths(kinds: Array, current: String) -> void:
	path_menu.clear()
	for i in kinds.size():
		path_menu.add_item(kinds[i]["label"], i)
		path_menu.set_item_metadata(i, kinds[i]["id"])
		if kinds[i]["id"] == current:
			path_menu.select(i)
	path_menu.visible = kinds.size() > 1
	path_title.visible = path_menu.visible


## Shows a route's `markers` along the scrub bar, and the box buttons if it has boxes.
func show_markers(markers: Array, length: float) -> void:
	ticks.set_markers(markers, length)
	var has_boxes := markers.any(func(m: Dictionary) -> bool: return m["kind"] == BOX_KIND)
	prev_box.visible = has_boxes
	next_box.visible = has_boxes


## Adds the route menu and the box buttons to `row`; both stay hidden until a route has them.
func _setup_path_controls(row: HBoxContainer) -> void:
	path_title.text = PATH_LABEL
	path_menu.tooltip_text = PATH_TIP
	path_menu.focus_mode = Control.FOCUS_NONE
	path_menu.item_selected.connect(
		func(index: int) -> void: path_selected.emit(String(path_menu.get_item_metadata(index)))
	)
	for button: Button in [prev_box, next_box]:
		button.tooltip_text = BOX_TIP
		button.focus_mode = Control.FOCUS_NONE
	prev_box.text = PREV_BOX_TEXT
	next_box.text = NEXT_BOX_TEXT
	prev_box.pressed.connect(func() -> void: box_jumped.emit(false))
	next_box.pressed.connect(func() -> void: box_jumped.emit(true))
	for node: Control in [path_title, path_menu, prev_box, next_box]:
		node.visible = false
		row.add_child(node)

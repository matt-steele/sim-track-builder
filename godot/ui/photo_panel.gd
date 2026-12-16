## The Background photo card (T-015, TRK-13): add or replace a photo to trace over,
## show or hide it, lock it, set its opacity, turn on its frame and handles on the
## map, and set its scale from two marks a known distance apart. Handle drags and
## mark clicks on the map come here as edits too; the view only reports them.
extends "res://ui/panel.gd"

const UnitSpin := preload("res://ui/unit_spin.gd")
const GlobalDialog := preload("res://ui/shell/global_dialog.gd")

const PhotoImage := preload("res://ui/photo_image.gd")
const TracePanel := preload("res://ui/trace_panel.gd")
const PhotoRightsDialog := preload("res://ui/photo_rights_dialog.gd")

## Words shown in the card.
const ADD_TEXT := "Add photo..."
const REPLACE_TEXT := "Replace photo..."
const NONE_TEXT := "No photo. Add an aerial photo or plan to trace the track over."
const STATE_TEXT := "%.0f m wide · turned %.1f°"
const MISSING_TEXT := "The file names a photo it does not hold."
const MARK_TEXT := "Set scale from two points"
const MARK_FIRST_TEXT := "Click the first point on the photo"
const MARK_SECOND_TEXT := "Click the second point"
const MARKED_TEXT := "%.1f m apart on the map. Their real distance:"
const APPLY_TEXT := "Apply scale"
const HINT_TEXT := "Drag the handles beside the frame to move, turn or scale the photo. For an exact scale, mark two features whose real distance you know, such as the ends of a straight."
## File filter for photos.
const FILTER := "*.jpg, *.jpeg, *.png, *.webp ; Photos"
## A fitted trace said what it made (T-147).
signal noticed(message: String)

## Remembered folder for the photo picker.
const FOLDER_KEY := "photo_folder"
## Opacity slider step, 0 to 1, and the distance box's step and smallest value, metres.
const OPACITY_STEP := 0.05
const DISTANCE_STEP := 0.1
const MIN_DISTANCE_M := 0.1

var state_label := Label.new()
var add_button := Button.new()
var remove_button := Button.new()
var settings := VBoxContainer.new()
var show_toggle := CheckButton.new()
var lock_toggle := CheckButton.new()
var opacity_slider := HSlider.new()
var edit_toggle := CheckButton.new()
var mark_button := Button.new()
var mark_label := Label.new()
var distance_box: SpinBox = UnitSpin.new()
var apply_button := Button.new()
var hint := Label.new()
var dialog := FileDialog.new()
## The rights notice the user accepts before the file picker opens (T-210).
var rights := PhotoRightsDialog.new()
## The global look and remembered place of the dialog.
var place: RefCounted = GlobalDialog.new(dialog, "photo_file", null)
## The scale marks placed so far, map metres (0, 1 or 2).
var marks := PackedVector2Array()
## The Trace the road section (T-147), below the photo's settings.
var trace: VBoxContainer = TracePanel.new()


func _build() -> void:
	add_child(heading("Background photo"))
	state_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	reserve_lines(state_label)
	add_child(state_label)
	var row := HBoxContainer.new()
	add_button.pressed.connect(rights.ask)
	remove_button.text = "Remove"
	remove_button.pressed.connect(remove_photo)
	row.add_child(add_button)
	row.add_child(remove_button)
	add_child(row)
	_build_settings()
	add_child(settings)
	_build_trace()
	_setup_dialog()


## The Trace the road section: its edits and messages pass through as this card's.
func _build_trace() -> void:
	add_child(trace)
	trace.setup(session)
	trace.edited.connect(edited.emit)
	trace.failed.connect(failed.emit)
	trace.selection_changed.connect(_trace_changed)
	trace.noticed.connect(noticed.emit)


## Tracing and marking both take map clicks, so starting one stops the other.
func _trace_changed() -> void:
	if trace.tracing() and marking():
		set_marking(false)
		return
	selection_changed.emit()

## The controls shown once there is a photo.
func _build_settings() -> void:
	settings.add_theme_constant_override("separation", GAP)
	show_toggle.text = "Show photo"
	show_toggle.toggled.connect(func(on: bool) -> void: report(session.set_photo_hidden(not on)))
	lock_toggle.text = "Lock in place"
	lock_toggle.toggled.connect(func(on: bool) -> void: report(session.set_photo_locked(on)))
	opacity_slider.min_value = TrackSession.photo_min_opacity()
	opacity_slider.max_value = 1.0
	opacity_slider.step = OPACITY_STEP
	opacity_slider.value_changed.connect(func(v: float) -> void: report(session.set_photo_opacity(v)))
	edit_toggle.text = "Edit on map"
	edit_toggle.toggled.connect(func(_on: bool) -> void: selection_changed.emit())
	mark_button.toggle_mode = true
	mark_button.text = MARK_TEXT
	mark_button.toggled.connect(func(on: bool) -> void: set_marking(on))
	distance_box.set_metric_range(MIN_DISTANCE_M, TrackSession.photo_max_mark_distance(), DISTANCE_STEP)
	apply_button.text = APPLY_TEXT
	apply_button.pressed.connect(apply_scale)
	hint.text = HINT_TEXT
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	mark_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	var opacity_label := Label.new()
	opacity_label.text = "Opacity"
	for control in [show_toggle, lock_toggle, opacity_label, opacity_slider, edit_toggle, mark_button, mark_label, distance_box, apply_button, hint]:
		settings.add_child(control)


func _setup_dialog() -> void:
	dialog.file_mode = FileDialog.FILE_MODE_OPEN_FILE
	dialog.access = FileDialog.ACCESS_FILESYSTEM
	dialog.filters = PackedStringArray([FILTER])
	dialog.file_selected.connect(load_path)
	add_child(dialog)
	# The picker opens only once the user accepts the rights notice (T-210).
	rights.confirmed.connect(_show_dialog)
	add_child(rights)


func _show_dialog() -> void:
	var folder := remembered_folder(FOLDER_KEY)
	if folder != "":
		dialog.current_dir = folder
	place.prefs = prefs
	place.show()


## Reads the photo at `path`, prepares it and adds it (replacing any photo).
func load_path(path: String) -> bool:
	var image := PhotoImage.load_file(path)
	if image == null:
		return report("That file could not be read as an image.")
	remember(FOLDER_KEY, path.get_base_dir())
	return load_image(image)


## Adds `image` as the photo, scaled and re-encoded the way the web app stores it.
func load_image(image: Image) -> bool:
	var prepared := PhotoImage.prepare(image, TrackSession.photo_max_px())
	var bytes := PhotoImage.encode(prepared, TrackSession.photo_jpeg_quality())
	set_marking(false)
	return report(session.load_photo(bytes, PhotoImage.JPEG_TYPE, prepared.get_width(), prepared.get_height()))


## Removes the photo and leaves its editing modes.
func remove_photo() -> bool:
	edit_toggle.set_pressed_no_signal(false)
	set_marking(false)
	return report(session.remove_photo())


## Shows (true) or hides the photo's frame and handles on the map. Closing the card
## (false) also stops tracing, so map clicks go back to the other tools.
func set_editing(on: bool) -> void:
	if not on and trace.tracing():
		trace.set_tracing(false)
	edit_toggle.set_pressed_no_signal(on)
	selection_changed.emit()


## Whether the photo's frame and handles show on the map.
func editing() -> bool:
	return edit_toggle.button_pressed and not session.photo_view().is_empty()


## Whether map clicks place scale marks.
func marking() -> bool:
	return mark_button.button_pressed


## Starts or stops placing scale marks; either way the marks start over.
func set_marking(on: bool) -> void:
	if on and trace.tracing():
		trace.set_tracing(false)
	mark_button.set_pressed_no_signal(on)
	marks = PackedVector2Array()
	selection_changed.emit()


## Places a scale mark at map position `at`; a third click starts a new pair. When the
## pair is complete the distance box starts at their map distance, ready to correct.
func add_mark(at: Vector2) -> void:
	if marks.size() >= 2:
		marks = PackedVector2Array()
	marks.append(at)
	if marks.size() == 2:
		distance_box.show_metric(maxf(marks[0].distance_to(marks[1]), MIN_DISTANCE_M))
	selection_changed.emit()


## Scales the photo so the two marks are the distance typed apart, then stops marking.
func apply_scale() -> bool:
	if marks.size() < 2:
		return report(MARK_FIRST_TEXT)
	var error: String = session.scale_photo_by_marks(marks[0], marks[1], distance_box.metric_value())
	if error == "":
		set_marking(false)
	return report(error)


## Starts a handle drag from map position `at`.
func begin_drag(handle: String, at: Vector2) -> bool:
	var error: String = session.begin_photo_drag(handle, at)
	return true if error == "" else report(error)


## Continues the handle drag to map position `at`.
func drag_to(at: Vector2) -> bool:
	return report(session.drag_photo_to(at))


## Ends the handle drag.
func end_drag() -> void:
	session.end_photo_drag()


func refresh() -> void:
	trace.refresh()
	var view: Dictionary = session.photo_view()
	var has_photo := not view.is_empty()
	add_button.text = REPLACE_TEXT if has_photo else ADD_TEXT
	remove_button.visible = has_photo
	settings.visible = has_photo
	if not has_photo:
		state_label.text = NONE_TEXT
		marks = PackedVector2Array()
		mark_button.set_pressed_no_signal(false)
		return
	state_label.text = Units.convert_text(STATE_TEXT % [view["width"], view["rotation_deg"]])
	if not view["has_image"]:
		state_label.text += " " + MISSING_TEXT
	show_toggle.set_pressed_no_signal(not view["hidden"])
	lock_toggle.set_pressed_no_signal(view["locked"])
	opacity_slider.set_value_no_signal(view["opacity"])
	mark_button.disabled = view["locked"]
	_show_marking()


## The marking prompt and the distance controls, for the marks placed so far.
func _show_marking() -> void:
	var prompts := [MARK_FIRST_TEXT, MARK_SECOND_TEXT, Units.convert_text(MARKED_TEXT % (marks[0].distance_to(marks[1]) if marks.size() == 2 else 0.0))]
	mark_label.visible = marking()
	mark_label.text = prompts[mini(marks.size(), 2)]
	distance_box.visible = marking() and marks.size() == 2
	apply_button.visible = distance_box.visible

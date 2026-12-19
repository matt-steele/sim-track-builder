## The export console: a window that shows the polished export's log live (the editor's own
## steps and everything Blender prints), with Copy, Save and Clear. It is opened by File >
## Export Console and when an export starts, and stays open after a failure. It is an
## AcceptDialog so it takes the app's dialog look (TP-152); it is not modal, so the editor
## (and its Cancel export button) stays usable while the log is open.
extends AcceptDialog

## Sent when the Cancel export button is pressed.
signal cancel_requested

const PolishConsoleLog := preload("res://ui/shell/polish_console_log.gd")
const EditorTheme := preload("res://ui/editor_theme.gd")

## Window title.
const TITLE_TEXT := "Export console"
## Button labels.
const COPY_TEXT := "Copy"
const SAVE_TEXT := "Save..."
const CLEAR_TEXT := "Clear"
const CANCEL_TEXT := "Cancel export"
## Frames of the spinner shown while an export runs, and how long each stays, seconds.
const SPINNER_FRAMES: PackedStringArray = ["|", "/", "-", "\\"]
const SPINNER_STEP_S := 0.15
## Text beside the spinner while an export runs.
const WORKING_TEXT := "Working..."
const CLOSE_TEXT := "Close"
## Short line above the log saying what it shows.
const CAPTION_TEXT := "What the editor and Blender printed during the export, newest last."
## Font names tried for the log text, in order, then the engine's own monospace.
const LOG_FONTS: PackedStringArray = ["Cascadia Mono", "Menlo", "Consolas", "DejaVu Sans Mono", "monospace"]
## Log text size, pixels.
const LOG_FONT_SIZE := 13
## File dialog filter and the suggested file name.
const SAVE_FILTER := "*.txt ; Text file"
const SAVE_NAME := "export-log.txt"
## Window size and the smallest the log area may shrink to, pixels.
const SIZE := Vector2i(900, 520)
const VIEW_MIN := Vector2(600, 300)
## Largest share of the screen the window may take.
const MAX_WINDOW_SHARE := 0.9

## The text being shown.
var log: RefCounted = PolishConsoleLog.new()
## Read-only view of the log.
var view := TextEdit.new()
## Buttons.
var copy_button := Button.new()
var save_button := Button.new()
var clear_button := Button.new()
## The spinner and its caption: visible only while an export runs.
var spinner := Label.new()
## Advances the spinner a frame at a time.
var spinner_timer := Timer.new()
## Index of the spinner frame shown.
var spinner_frame := 0
## Stops the running export; off while none runs.
var cancel_button := Button.new()
## Chooses where to save the log.
var save_dialog := FileDialog.new()


func _init() -> void:
	# Step 1: the window takes the app's dialog look and stays out of the editor's way.
	title = TITLE_TEXT
	size = SIZE
	visible = false
	exclusive = false
	theme_type_variation = EditorTheme.GLOBAL_DIALOG_VARIATION
	ok_button_text = CLOSE_TEXT
	close_requested.connect(hide)
	# Step 2: caption, log and the action row, spaced like the other dialogs.
	var column := VBoxContainer.new()
	column.add_theme_constant_override("separation", EditorTheme.SPACING_FIELD)
	var caption := Label.new()
	caption.text = CAPTION_TEXT
	caption.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	column.add_child(caption)
	_style_view()
	column.add_child(view)
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", EditorTheme.LIST_SEPARATION)
	_add_button(row, copy_button, COPY_TEXT, copy_all)
	copy_button.theme_type_variation = EditorTheme.PRIMARY_VARIATION
	_add_button(row, save_button, SAVE_TEXT, save_dialog.popup_centered_ratio)
	_add_button(row, clear_button, CLEAR_TEXT, clear)
	_add_button(row, cancel_button, CANCEL_TEXT, cancel_requested.emit)
	spinner.visible = false
	spinner.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	row.add_child(spinner)
	spinner_timer.wait_time = SPINNER_STEP_S
	spinner_timer.timeout.connect(advance_spinner)
	add_child(spinner_timer)
	cancel_button.disabled = true
	column.add_child(row)
	add_child(column)
	save_dialog.file_mode = FileDialog.FILE_MODE_SAVE_FILE
	save_dialog.access = FileDialog.ACCESS_FILESYSTEM
	save_dialog.add_filter(SAVE_FILTER)
	save_dialog.current_file = SAVE_NAME
	save_dialog.file_selected.connect(save_to)
	add_child(save_dialog)
	log.line_added.connect(_on_line_added)


## Turns the Cancel export button on while an export runs, off otherwise.
func set_running(running: bool) -> void:
	cancel_button.disabled = not running
	spinner.visible = running
	if running:
		advance_spinner()
		spinner_timer.start()
	else:
		spinner_timer.stop()


## Shows the next spinner frame beside the working caption.
func advance_spinner() -> void:
	spinner_frame = (spinner_frame + 1) % SPINNER_FRAMES.size()
	spinner.text = "%s %s" % [SPINNER_FRAMES[spinner_frame], WORKING_TEXT]


## Adds a line the editor wrote.
func add(text: String) -> void:
	log.add(text)


## Adds a line the build printed.
func add_raw(line: String) -> void:
	log.add_raw(line)


## Shows the window, centred, with the newest line in view.
func open() -> void:
	popup_centered_clamped(SIZE, MAX_WINDOW_SHARE)
	view.scroll_vertical = view.get_line_count()


## Puts the whole log on the clipboard.
func copy_all() -> void:
	DisplayServer.clipboard_set(log.text())


## Writes the whole log to `path`. Returns true when it was written.
func save_to(path: String) -> bool:
	var file := FileAccess.open(path, FileAccess.WRITE)
	if file == null:
		return false
	file.store_string(log.text())
	return true


## Empties the log and the view.
func clear() -> void:
	log.clear()
	view.text = ""


## Makes the log read as a log: read-only, monospace, wrapped, on the control colour.
func _style_view() -> void:
	view.editable = false
	view.custom_minimum_size = VIEW_MIN
	view.wrap_mode = TextEdit.LINE_WRAPPING_BOUNDARY
	view.size_flags_vertical = Control.SIZE_EXPAND_FILL
	var font := SystemFont.new()
	font.font_names = LOG_FONTS
	view.add_theme_font_override("font", font)
	view.add_theme_font_size_override("font_size", LOG_FONT_SIZE)
	view.add_theme_color_override("font_readonly_color", EditorTheme.COLOUR_TEXT)


## Adds one button to `row`.
func _add_button(row: Control, button: Button, text: String, action: Callable) -> void:
	button.text = text
	button.pressed.connect(action)
	row.add_child(button)


## Shows a new line, and keeps the view at the bottom if it was there.
func _on_line_added(line: String) -> void:
	var at_bottom := view.scroll_vertical >= view.get_line_count() - view.get_visible_line_count() - 1
	view.text += line + "\n"
	if at_bottom:
		view.scroll_vertical = view.get_line_count()

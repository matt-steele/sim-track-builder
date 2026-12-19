## The export console: a window that shows the polished export's log live (the editor's own
## steps and everything Blender prints), with Copy, Save and Clear. It is opened by File >
## Export console and when an export starts, and stays open after a failure.
extends Window

const PolishConsoleLog := preload("res://ui/shell/polish_console_log.gd")

## Window title.
const TITLE_TEXT := "Export console"
## Button labels.
const COPY_TEXT := "Copy"
const SAVE_TEXT := "Save..."
const CLEAR_TEXT := "Clear"
const CLOSE_TEXT := "Close"
## File dialog filter and the suggested file name.
const SAVE_FILTER := "*.txt ; Text file"
const SAVE_NAME := "export-log.txt"
## Window size and margin, pixels.
const SIZE := Vector2i(900, 520)
const MARGIN := 8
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
var close_button := Button.new()
## Chooses where to save the log.
var save_dialog := FileDialog.new()


func _init() -> void:
	title = TITLE_TEXT
	size = SIZE
	visible = false
	close_requested.connect(hide)
	var margin := MarginContainer.new()
	margin.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	for side in ["left", "right", "top", "bottom"]:
		margin.add_theme_constant_override("margin_" + side, MARGIN)
	var column := VBoxContainer.new()
	view.editable = false
	view.size_flags_vertical = Control.SIZE_EXPAND_FILL
	column.add_child(view)
	var row := HBoxContainer.new()
	_add_button(row, copy_button, COPY_TEXT, copy_all)
	_add_button(row, save_button, SAVE_TEXT, save_dialog.popup_centered_ratio)
	_add_button(row, clear_button, CLEAR_TEXT, clear)
	_add_button(row, close_button, CLOSE_TEXT, hide)
	column.add_child(row)
	margin.add_child(column)
	add_child(margin)
	save_dialog.file_mode = FileDialog.FILE_MODE_SAVE_FILE
	save_dialog.access = FileDialog.ACCESS_FILESYSTEM
	save_dialog.add_filter(SAVE_FILTER)
	save_dialog.current_file = SAVE_NAME
	save_dialog.file_selected.connect(save_to)
	add_child(save_dialog)
	log.line_added.connect(_on_line_added)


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

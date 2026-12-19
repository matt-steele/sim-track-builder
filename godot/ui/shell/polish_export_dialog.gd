## File > Export > Polished export... (TP-141): choose .kn5, .stbg or both, the folder to
## write to and, as a placeholder for STBG-23, the preview exe. Pressing Export sends the
## filled-in request (polish_request.gd) on `requested`; the quick AC export stays one
## menu item away and is offered here as the fallback.
extends ConfirmationDialog

const PolishRequest := preload("res://ui/shell/polish_request.gd")

## Sent when the user confirms a request that is ready to run.
signal requested(request: RefCounted)
## Sent when the user asks for the quick AC export instead.
signal quick_export_requested

## Dialog title.
const TITLE_TEXT := "Polished export"
## Text of the confirm button.
const EXPORT_TEXT := "Export"
## Label of the kn5 tick box.
const KN5_TEXT := ".kn5 (Assetto Corsa and Formula Libre)"
## Label of the stbg tick box.
const STBG_TEXT := ".stbg (Formula Libre)"
## Label of the preview exe tick box.
const PREVIEW_TEXT := "Also build a preview exe"
## Tooltip of the preview exe tick box, which is off until STBG-23 lands.
const PREVIEW_TIP := "Planned (STBG-23); not available yet."
## Label of the folder field.
const FOLDER_TEXT := "Write to folder"
## Text of the folder chooser button.
const BROWSE_TEXT := "Choose folder..."
## Text of the quick export button.
const QUICK_TEXT := "Quick AC export instead"
## Explains the stages the export runs.
const NOTE_TEXT := "Both formats first write the Blender ground-truth files, then the chosen packages."
## Size of the dialog, pixels.
const SIZE := Vector2i(460, 360)
## Largest share of the window the dialog may take, so its buttons stay in view.
const MAX_WINDOW_SHARE := 0.9
## Width the wrapped texts wrap at, pixels. Without it the texts wrap one word per line, the
## dialog grows very tall and its Export and Cancel buttons fall below the window.
const TEXT_WIDTH := 420.0

## The tick box for each format, by format id.
var format_boxes := {}
## Preview exe tick box (disabled placeholder).
var preview_box := CheckBox.new()
## The output folder field.
var folder_edit := LineEdit.new()
## Says why Export is off; hidden while the request is ready.
var hint := Label.new()
## Falls back to the quick AC export.
var quick_button := Button.new()
## Chooses the folder.
var folder_dialog := FileDialog.new()


func _init() -> void:
	title = TITLE_TEXT
	ok_button_text = EXPORT_TEXT
	size = SIZE
	var box := VBoxContainer.new()
	box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_add_format(box, PolishRequest.FORMAT_KN5, KN5_TEXT)
	_add_format(box, PolishRequest.FORMAT_STBG, STBG_TEXT)
	preview_box.text = PREVIEW_TEXT
	preview_box.tooltip_text = PREVIEW_TIP
	preview_box.disabled = true
	box.add_child(preview_box)
	var folder_label := Label.new()
	folder_label.text = FOLDER_TEXT
	box.add_child(folder_label)
	folder_edit.text_changed.connect(func(_text: String) -> void: refresh())
	box.add_child(folder_edit)
	var browse := Button.new()
	browse.text = BROWSE_TEXT
	browse.pressed.connect(folder_dialog.popup_centered_ratio)
	box.add_child(browse)
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.custom_minimum_size.x = TEXT_WIDTH
	box.add_child(hint)
	var note := Label.new()
	note.text = NOTE_TEXT
	note.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	note.custom_minimum_size.x = TEXT_WIDTH
	box.add_child(note)
	quick_button.text = QUICK_TEXT
	quick_button.pressed.connect(_on_quick)
	box.add_child(quick_button)
	folder_dialog.file_mode = FileDialog.FILE_MODE_OPEN_DIR
	folder_dialog.access = FileDialog.ACCESS_FILESYSTEM
	folder_dialog.dir_selected.connect(set_folder)
	box.add_child(folder_dialog)
	add_child(box)
	confirmed.connect(_on_confirmed)
	refresh()


## Starts the dialog from `folder` with `formats` ticked, and opens it.
func open_with(folder: String, formats: Array) -> void:
	folder_edit.text = folder
	for format: String in PolishRequest.FORMATS:
		format_boxes[format].button_pressed = formats.has(format)
	refresh()
	# Shrink to the content (a dialog reopened after a long hint keeps its old height), then
	# centre it, keeping it inside the window.
	reset_size()
	popup_centered_clamped(SIZE, MAX_WINDOW_SHARE)


## Puts `path` in the folder field.
func set_folder(path: String) -> void:
	folder_edit.text = path
	refresh()


## The request the dialog currently describes.
func current_request() -> RefCounted:
	var request: RefCounted = PolishRequest.new()
	for format: String in PolishRequest.FORMATS:
		request.set_format(format, format_boxes[format].button_pressed)
	request.folder = folder_edit.text
	request.preview_exe = preview_box.button_pressed
	return request


## Shows what stops the request and turns Export off while something does.
func refresh() -> void:
	var problem: String = current_request().problem()
	hint.text = problem
	hint.visible = not problem.is_empty()
	get_ok_button().disabled = not problem.is_empty()


## Adds one format tick box to `parent`.
func _add_format(parent: Control, format: String, text: String) -> void:
	var tick := CheckBox.new()
	tick.text = text
	tick.toggled.connect(func(_on: bool) -> void: refresh())
	format_boxes[format] = tick
	parent.add_child(tick)


## Sends the request when it is ready.
func _on_confirmed() -> void:
	var request := current_request()
	if request.problem().is_empty():
		requested.emit(request)


## Closes the dialog and asks for the quick export.
func _on_quick() -> void:
	hide()
	quick_export_requested.emit()

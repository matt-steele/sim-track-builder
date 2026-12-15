## The toolbar: undo and redo (NFR-5), open and save `.stbtrack` files (TRK-19),
## the built-in presets, and fitting the view.
extends "res://ui/panel.gd"

## Sent when the view should fit the whole layout (after opening a file or preset).
signal fit_requested

## File filter for track files.
const Preferences := preload("res://ui/preferences.gd")

## File filter for track files.
const FILTER := "*.stbtrack ; Track files"

var undo_button := Button.new()
var redo_button := Button.new()
var open_button := Button.new()
var save_button := Button.new()
var fit_button := Button.new()
var presets := MenuButton.new()
var open_dialog := FileDialog.new()
var save_dialog := FileDialog.new()


func _build() -> void:
	var row := HBoxContainer.new()
	for pair in [[undo_button, "Undo", undo], [redo_button, "Redo", redo], [open_button, "Open...", _show_open],
			[save_button, "Save...", _show_save], [fit_button, "Fit view", fit_requested.emit]]:
		var button: Button = pair[0]
		button.text = pair[1]
		button.pressed.connect(pair[2])
		row.add_child(button)
	presets.text = "Presets"
	presets.flat = false
	for name in TrackSession.preset_names():
		presets.get_popup().add_item(name)
	presets.get_popup().index_pressed.connect(func(i: int) -> void: load_preset(i))
	row.add_child(presets)
	add_child(row)
	_setup_dialog(open_dialog, FileDialog.FILE_MODE_OPEN_FILE, open_file)
	_setup_dialog(save_dialog, FileDialog.FILE_MODE_SAVE_FILE, save_file)


func _setup_dialog(dialog: FileDialog, mode: FileDialog.FileMode, on_path: Callable) -> void:
	dialog.file_mode = mode
	dialog.access = FileDialog.ACCESS_FILESYSTEM
	dialog.filters = PackedStringArray([FILTER])
	dialog.file_selected.connect(on_path)
	add_child(dialog)


func _show_open() -> void:
	_start_in_remembered(open_dialog, Preferences.KEY_OPEN_FOLDER)
	open_dialog.popup_file_dialog()


func _show_save() -> void:
	_start_in_remembered(save_dialog, Preferences.KEY_SAVE_FOLDER)
	save_dialog.popup_file_dialog()


## Makes `dialog` open in the folder remembered under `key`, when there is one.
func _start_in_remembered(dialog: FileDialog, key: String) -> void:
	var folder := remembered_folder(key)
	if folder != "":
		dialog.current_dir = folder


## Steps back one edit.
func undo() -> bool:
	return session.undo() and report("")


## Steps forward one undone edit.
func redo() -> bool:
	return session.redo() and report("")


## Opens a track file and fits the view to it.
func open_file(path: String) -> bool:
	var ok := report(session.open_file(path))
	if ok:
		remember(Preferences.KEY_OPEN_FOLDER, path.get_base_dir())
		fit_requested.emit()
	return ok


## Saves the track; a track with no name takes the file's name.
func save_file(path: String) -> bool:
	var name := path.get_file().get_basename() if session.track_name() == "" else ""
	var ok := report(session.save_file(path, name))
	if ok:
		remember(Preferences.KEY_SAVE_FOLDER, path.get_base_dir())
	return ok


## Opens a built-in preset and fits the view to it.
func load_preset(index: int) -> bool:
	var ok := report(session.load_preset(index))
	if ok:
		fit_requested.emit()
	return ok


func refresh() -> void:
	undo_button.disabled = not session.can_undo()
	redo_button.disabled = not session.can_redo()

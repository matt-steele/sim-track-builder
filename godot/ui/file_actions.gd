## File handling behind the File and Edit menus (TRK-19, NFR-5): new track, open,
## open recent, presets, save, save as, undo and redo. It has no controls of its own
## (the menu bar and shortcuts call it), only the file dialogs. It remembers the file
## being edited, so Save writes back to it, and keeps the recent files list.
extends "res://ui/panel.gd"

## Sent when the view should fit the whole layout (after a new track, file or preset).
signal fit_requested
## Sent after a successful save, with the path written (U-28).
signal saved(path: String)

const Preferences := preload("res://ui/preferences.gd")
const GlobalDialog := preload("res://ui/shell/global_dialog.gd")

## File filter for track files.
const FILTER := "*.stbtrack ; Track files"
## Shown as the file name while the track has never been saved.
const UNTITLED := "Untitled"

var open_dialog := FileDialog.new()
var save_dialog := FileDialog.new()
## The global look and remembered places of the two dialogs (the preferences arrive after build).
var open_place: RefCounted
var save_place: RefCounted
## The file the track was last opened from or saved to; empty while untitled.
var current_path := ""


func _build() -> void:
	_setup_dialog(open_dialog, FileDialog.FILE_MODE_OPEN_FILE, open_file)
	_setup_dialog(save_dialog, FileDialog.FILE_MODE_SAVE_FILE, save_file)
	open_place = GlobalDialog.new(open_dialog, "open_file", prefs)
	save_place = GlobalDialog.new(save_dialog, "save_file", prefs)
	current_path = remembered(Preferences.KEY_CURRENT_FILE)


func _setup_dialog(dialog: FileDialog, mode: FileDialog.FileMode, on_path: Callable) -> void:
	dialog.file_mode = mode
	dialog.access = FileDialog.ACCESS_FILESYSTEM
	dialog.filters = PackedStringArray([FILTER])
	dialog.file_selected.connect(on_path)
	add_child(dialog)


## Shows the open dialog, starting in the track's own folder (see `start_folder`).
func show_open() -> void:
	_start_in(open_dialog, Preferences.KEY_OPEN_FOLDER)
	open_place.prefs = prefs
	open_place.show()


## Shows the save dialog (Save as), starting in the track's own folder (see `start_folder`).
func show_save_as() -> void:
	_start_in(save_dialog, Preferences.KEY_SAVE_FOLDER)
	save_place.prefs = prefs
	save_place.show()


## Makes `dialog` open in `start_folder(key)`.
func _start_in(dialog: FileDialog, key: String) -> void:
	dialog.current_dir = start_folder(key)


## Where a file dialog starts (U-25): the folder of the track being edited, else the
## folder remembered under `key`, else the user's Documents folder. A folder that no
## longer exists is skipped.
func start_folder(key: String) -> String:
	var own := current_path.get_base_dir()
	if current_path != "" and DirAccess.dir_exists_absolute(own):
		return own
	return remembered_folder(key, OS.get_system_dir(OS.SYSTEM_DIR_DOCUMENTS))


## The name shown for the track, such as "mugello.stbtrack". A track with no file yet
## (a preset, or one opened some other way) shows its own name; only a track with
## neither shows "Untitled" (T-196).
func file_name() -> String:
	# A saved or opened file's own name comes first, then the track's name, then the default.
	if current_path != "":
		return current_path.get_file()
	var own_name: String = session.track_name().strip_edges()
	return UNTITLED if own_name == "" else own_name


## The recent files, newest first (empty when preferences are not kept).
func recent_files() -> PackedStringArray:
	return PackedStringArray() if prefs == null else prefs.recent_files()


## Steps back one edit.
func undo() -> bool:
	return session.undo() and report("")


## Steps forward one undone edit.
func redo() -> bool:
	return session.redo() and report("")


## Starts a new, default track (undoable) and forgets the file, so Save asks for one.
func new_track() -> bool:
	var ok := report(session.new_track())
	if ok:
		_set_current("")
		fit_requested.emit()
	return ok


## Opens a track file and fits the view to it.
func open_file(path: String) -> bool:
	var ok := report(session.open_file(path))
	if ok:
		remember(Preferences.KEY_OPEN_FOLDER, path.get_base_dir())
		_set_current(path)
		fit_requested.emit()
	return ok


## Saves the track to `path`; a track with no name takes the file's name.
func save_file(path: String) -> bool:
	var name := path.get_file().get_basename() if session.track_name() == "" else ""
	var ok := report(session.save_file(path, name))
	if ok:
		remember(Preferences.KEY_SAVE_FOLDER, path.get_base_dir())
		_set_current(path)
		saved.emit(path)
	return ok


## Saves to the current file, or asks for one (Save as) while untitled. Returns
## true when it saved now.
func save() -> bool:
	if current_path == "":
		show_save_as()
		return false
	return save_file(current_path)


## Forgets the file being edited, so Save asks for one (Save as) instead of overwriting it.
func forget_file() -> void:
	_set_current("")


## Opens a built-in preset and fits the view to it; the preset is a new, untitled track.
func load_preset(index: int) -> bool:
	var ok := report(session.load_preset(index))
	if ok:
		_set_current("")
		fit_requested.emit()
	return ok


## Remembers the file being edited, and puts a real file first in the recent list.
func _set_current(path: String) -> void:
	current_path = path
	remember(Preferences.KEY_CURRENT_FILE, path)
	if path != "" and prefs != null:
		prefs.add_recent_file(path)

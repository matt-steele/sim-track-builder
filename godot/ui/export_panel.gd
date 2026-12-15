## Export to an Assetto Corsa track folder. With "Re-export after each change"
## on, every edit re-exports shortly after the editing pauses, so the folder AC
## loads always holds the current layout.
extends "res://ui/panel.gd"

## Sent after each export attempt with the result to show.
signal exported(ok: bool, message: String)

const Preferences := preload("res://ui/preferences.gd")

## Track id (folder name) shown at start.
const DEFAULT_ID := "my_track"
## Seconds to wait after the last edit before a live re-export, so a drag exports once.
const LIVE_DELAY_S := 0.6

var track_id := LineEdit.new()
var out_dir := LineEdit.new()
var live := CheckBox.new()
var export_button := Button.new()
var dialog := FileDialog.new()
var timer := Timer.new()


func _build() -> void:
	add_child(heading("Export"))
	_add_labelled("Track id (folder name)", track_id)
	track_id.text = remembered(Preferences.KEY_TRACK_ID, DEFAULT_ID)
	_add_labelled("Export into folder", out_dir)
	out_dir.text = remembered_folder(Preferences.KEY_EXPORT_FOLDER, default_folder())
	var browse := Button.new()
	browse.text = "Choose folder..."
	browse.pressed.connect(func() -> void: dialog.popup_file_dialog())
	add_child(browse)
	dialog.file_mode = FileDialog.FILE_MODE_OPEN_DIR
	dialog.access = FileDialog.ACCESS_FILESYSTEM
	dialog.dir_selected.connect(func(path: String) -> void: out_dir.text = path)
	add_child(dialog)
	export_button.text = "Export track"
	export_button.theme_type_variation = EditorTheme.PRIMARY_VARIATION
	export_button.pressed.connect(export_track)
	add_child(export_button)
	live.text = "Re-export after each change"
	add_child(live)
	timer.one_shot = true
	timer.wait_time = LIVE_DELAY_S
	timer.timeout.connect(export_track)
	add_child(timer)


func _add_labelled(text: String, field: Control) -> void:
	var label := Label.new()
	label.text = text
	add_child(label)
	add_child(field)


## Documents if the system has one, else the app's own data folder.
static func default_folder() -> String:
	var docs := OS.get_system_dir(OS.SYSTEM_DIR_DOCUMENTS)
	return docs if docs != "" else OS.get_user_data_dir()


## Called after every edit: restarts the live re-export countdown when live export is on.
func on_edited() -> void:
	if live.button_pressed:
		timer.start()


## Writes the track folder and reports where, or why not, plus any note from the
## export (such as a grid cut down to fit a short straight). Returns true on success.
func export_track() -> bool:
	var result: Dictionary = session.export_track(out_dir.text, track_id.text)
	var ok: bool = result["ok"]
	var message: String = result["message"]
	var note: String = result.get("note", "")
	if ok:
		remember(Preferences.KEY_EXPORT_FOLDER, out_dir.text)
		remember(Preferences.KEY_TRACK_ID, track_id.text)
		message = "Exported to %s\nCopy that folder into assettocorsa/content/tracks." % message
		if not note.is_empty():
			message += "\n" + note
	else:
		message = "Export failed: %s" % message
	exported.emit(ok, message)
	return ok

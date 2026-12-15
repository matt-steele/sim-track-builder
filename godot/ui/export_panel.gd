## Export to an Assetto Corsa track folder. With "Re-export after each change"
## on, every edit re-exports shortly after the editing pauses, so the folder AC
## loads always holds the current layout. The track id is checked against AC's
## rule as you type (T-069): a hint says what is wrong, a button puts in the nearest
## id that works, and Export stays off until the id is fixed.
extends "res://ui/panel.gd"

## Sent after each export attempt with the result to show.
signal exported(ok: bool, message: String)

const Preferences := preload("res://ui/preferences.gd")

## Text of the button that puts in the suggested id; %s is that id.
const FIX_TEXT := "Use \"%s\""
## Seconds to wait after the last edit before a live re-export, so a drag exports once.
const LIVE_DELAY_S := 0.6

var track_id := LineEdit.new()
## Says what is wrong with the typed id; hidden while it is fine.
var id_hint := Label.new()
## Replaces the typed id with the nearest one that follows the rule.
var fix_button := Button.new()
var out_dir := LineEdit.new()
var live := CheckBox.new()
var export_button := Button.new()
var dialog := FileDialog.new()
var timer := Timer.new()


func _build() -> void:
	add_child(heading("Export"))
	_add_labelled("Track id (folder name)", track_id)
	track_id.text = remembered(Preferences.KEY_TRACK_ID, TrackSession.default_track_id())
	track_id.placeholder_text = TrackSession.default_track_id()
	track_id.text_changed.connect(func(_text: String) -> void: check_id())
	id_hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	id_hint.add_theme_color_override("font_color", EditorTheme.COLOUR_WARNING)
	add_child(id_hint)
	fix_button.pressed.connect(use_suggested_id)
	add_child(fix_button)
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
	check_id()


func _add_labelled(text: String, field: Control) -> void:
	var label := Label.new()
	label.text = text
	add_child(label)
	add_child(field)


## Documents if the system has one, else the app's own data folder.
static func default_folder() -> String:
	var docs := OS.get_system_dir(OS.SYSTEM_DIR_DOCUMENTS)
	return docs if docs != "" else OS.get_user_data_dir()


## Checks the typed id against AC's rule: shows the hint and the fix button and
## turns Export off while it is wrong. Returns true when the id is fine.
func check_id() -> bool:
	var problem: String = TrackSession.track_id_problem(track_id.text)
	var ok := problem.is_empty()
	id_hint.text = problem
	id_hint.visible = not ok
	fix_button.text = FIX_TEXT % TrackSession.suggest_track_id(track_id.text)
	fix_button.visible = not ok
	export_button.disabled = not ok
	return ok


## Replaces the typed id with the nearest one that follows the rule.
func use_suggested_id() -> void:
	track_id.text = TrackSession.suggest_track_id(track_id.text)
	check_id()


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

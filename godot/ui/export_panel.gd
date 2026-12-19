## The destination of an export (track id, folder, live re-export) and the last export's
## result. Its destination group lives in the Export dialog (ui/shell/export_dialog.gd).
## With "Re-export after each change"
## on, every edit re-exports shortly after the editing pauses, so the folder AC
## loads always holds the current layout. Exports run in the background (T-051):
## the editor keeps working while one runs, a newer edit replaces a waiting
## export, and a status line under the button says exporting, done or failed. The track id is checked against AC's
## rule as you type (T-069): a hint says what is wrong, a button puts in the nearest
## id that works, and Export stays off until the id is fixed.
extends "res://ui/panel.gd"

## Sent after each export attempt with the result to show.
signal exported(ok: bool, message: String)
## Sent each time the typed track id is checked, with whether it follows AC's rule.
signal id_checked(ok: bool)
## Sent when the export folder changes, typed or chosen, so the export dialog can re-check it.
signal folder_changed

const Preferences := preload("res://ui/preferences.gd")
const GlobalDialog := preload("res://ui/shell/global_dialog.gd")
const DetailsPanel := preload("res://ui/details_panel.gd")
const PerformancePanel := preload("res://ui/performance_panel.gd")

## Text of the button that puts in the suggested id; %s is that id.
const FIX_TEXT := "Use \"%s\""
## Seconds to wait after the last edit before a live re-export, so a drag exports once.
const LIVE_DELAY_S := 0.6
## Seconds between checks on a running export.
const POLL_S := 0.05
## Milliseconds `export_and_wait` sleeps between checks.
const WAIT_STEP_MS := 5
## Longest `export_and_wait` waits for an export, milliseconds.
const WAIT_LIMIT_MS := 120000
## Status line while an export runs.
const EXPORTING_TEXT := "Exporting..."
## Status line after an export; %s is the time it finished.
const EXPORTED_TEXT := "Exported at %s"
## Message after a Blender Toolkit packet is written; %s is its folder.
const BLENDER_DONE_TEXT := "Exported the Blender Toolkit packet to %s\nIt holds the contract JSON, the AC zip, the aerial photo, a save and checksums for the Blender project."
## Status line after a failed export; %s is the time it failed.
const FAILED_TEXT := "Export failed at %s"
## Label of the live re-export switch (shown only for the Quick AC preset).
const LIVE_TEXT := "Re-export after each change"
## Text of the button that copies a failure's details.
const COPY_TEXT := "Copy details"
## What is copied for a failure: the status line, then the reason.
const DETAILS_TEXT := "%s\n%s"

## Why the last export failed, in full; hidden while it did not.
var failure_reason := Label.new()
## Puts the last failure's details on the clipboard, for a bug report.
var copy_button := Button.new()
## The details the copy button copies: when it failed and why.
var failure_details := ""

## The destination group (track id, folder, live re-export). The export dialog adopts it,
## so the folder is chosen where the export starts; until then it is this panel's child.
var destination := VBoxContainer.new()
var track_id := LineEdit.new()
## Says what is wrong with the typed id; hidden while it is fine.
var id_hint := Label.new()
## Replaces the typed id with the nearest one that follows the rule.
var fix_button := Button.new()
var out_dir := LineEdit.new()
var live := CheckBox.new()
var dialog := FileDialog.new()
## The global look and remembered place of the dialog.
var place: RefCounted = GlobalDialog.new(dialog, "export_folder", null)
var timer := Timer.new()
## Says whether an export is running, or how the last one went.
var export_status := Label.new()
## The track details group (B-09); its edits count as this panel's edits.
var details: VBoxContainer = DetailsPanel.new()
## The performance preset group; its edits count as this panel's edits.
var performance: VBoxContainer = PerformancePanel.new()
## Checks a running export for its result.
var poll_timer := Timer.new()
## Whether the last reported export succeeded.
var last_ok := false
## Whether the newest export started is a Blender Toolkit packet rather than a track folder.
var _blender_packet := false
## The target saved with the track that the fields last took, as [id, folder], so a
## refresh changes the fields only when the saved target is different (a file opened).
var _synced_target := ["", ""]
## The track name the id was last taken from, so a newly named track gets a new id.
var _synced_name := ""


## Shows the folder chooser where the user last left it.
func show_folder_dialog() -> void:
	place.prefs = prefs
	place.show()


func _build() -> void:
	_build_details()
	add_child(heading("Last export"))
	destination.add_theme_constant_override("separation", GAP)
	add_child(destination)
	_add_labelled("Track id (folder name)", track_id)
	track_id.text = remembered(Preferences.KEY_TRACK_ID, TrackSession.default_track_id())
	track_id.placeholder_text = TrackSession.default_track_id()
	track_id.text_changed.connect(func(_text: String) -> void: check_id())
	id_hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	id_hint.add_theme_color_override("font_color", EditorTheme.COLOUR_WARNING)
	destination.add_child(id_hint)
	fix_button.pressed.connect(use_suggested_id)
	destination.add_child(fix_button)
	_add_labelled("Export into folder", out_dir)
	out_dir.text = remembered_folder(Preferences.KEY_EXPORT_FOLDER, default_folder())
	var browse := Button.new()
	browse.text = "Choose folder..."
	browse.pressed.connect(show_folder_dialog)
	destination.add_child(browse)
	dialog.file_mode = FileDialog.FILE_MODE_OPEN_DIR
	dialog.access = FileDialog.ACCESS_FILESYSTEM
	dialog.dir_selected.connect(set_folder)
	out_dir.text_changed.connect(func(_text: String) -> void: folder_changed.emit())
	destination.add_child(dialog)
	export_status.visible = false
	add_child(export_status)
	failure_reason.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	failure_reason.add_theme_color_override("font_color", EditorTheme.COLOUR_WARNING)
	add_child(failure_reason)
	copy_button.text = COPY_TEXT
	copy_button.pressed.connect(copy_failure_details)
	add_child(copy_button)
	_show_failure("")
	live.text = LIVE_TEXT
	destination.add_child(live)
	timer.one_shot = true
	timer.wait_time = LIVE_DELAY_S
	timer.timeout.connect(export_track)
	add_child(timer)
	poll_timer.wait_time = POLL_S
	poll_timer.timeout.connect(poll_export)
	add_child(poll_timer)
	check_id()


## Puts `path` in the folder field and says so: setting a field's text in code sends no
## `text_changed`, which left the export dialog's Export button grey after Choose folder.
func set_folder(path: String) -> void:
	out_dir.text = path
	folder_changed.emit()


## Adds the track details group on top, and passes its edits and refusals on.
func _build_details() -> void:
	details.prefs = prefs
	details.setup(session)
	details.edited.connect(edited.emit)
	details.failed.connect(failed.emit)
	add_child(details)
	performance.prefs = prefs
	performance.setup(session)
	performance.edited.connect(edited.emit)
	performance.failed.connect(failed.emit)
	add_child(performance)


## Shows the session's current track details.
func refresh() -> void:
	if details.session != null:
		details.refresh()
	if performance.session != null:
		performance.refresh()
	if session != null:
		_sync_target()


## Takes the id and folder saved with the track (T-152) into the fields when they are
## new; with none saved, a newly named track suggests an id from its name.
func _sync_target() -> void:
	var saved: Dictionary = session.export_target()
	var target := [saved["id"], saved["folder"]]
	if not saved["id"].is_empty():
		if target != _synced_target:
			track_id.text = saved["id"]
			if DirAccess.dir_exists_absolute(saved["folder"]):
				set_folder(saved["folder"])
			_synced_target = target
			check_id()
		return
	var track_name: String = session.track_name()
	if not track_name.is_empty() and track_name != _synced_name:
		track_id.text = TrackSession.suggest_track_id(track_name)
		check_id()
	_synced_name = track_name


## Adds `text` as a label and `field` under it, in the destination group.
func _add_labelled(text: String, field: Control) -> void:
	var label := Label.new()
	label.text = text
	destination.add_child(label)
	destination.add_child(field)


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
	id_checked.emit(ok)
	return ok


## Replaces the typed id with the nearest one that follows the rule.
func use_suggested_id() -> void:
	track_id.text = TrackSession.suggest_track_id(track_id.text)
	check_id()


## Called after every edit: restarts the live re-export countdown when live export is on.
func on_edited() -> void:
	if live.button_pressed:
		timer.start()


## Starts writing the track folder in the background, in place of any export
## still waiting; `poll_export` reports the result when it is done. Returns false,
## and reports why, when the export could not start.
func export_track() -> bool:
	return _start(session.start_export(out_dir.text, track_id.text), false)


## Starts building the Blender Toolkit packet in the background (File > Export to >
## Blender Toolkit), in place of any export still waiting. Returns false, and reports
## why, when it could not start.
func export_blender_packet() -> bool:
	return _start(session.start_blender_export(out_dir.text, track_id.text), true)


## After an export was asked for: reports `problem` (empty when it was queued) or shows
## that it is running, and remembers whether it is a packet so its result reads right.
func _start(problem: String, blender_packet: bool) -> bool:
	_blender_packet = blender_packet
	if not problem.is_empty():
		_report({"ok": false, "message": problem, "note": ""})
		return false
	_show_status(EXPORTING_TEXT)
	_show_failure("")
	poll_timer.start()
	return true


## Checks the running export: when it has finished, stops checking and reports the
## result. Returns true when a result was reported.
func poll_export() -> bool:
	var result: Dictionary = session.poll_export()
	if not result["ready"]:
		# Nothing running any more means the result was already taken.
		if not session.export_busy():
			poll_timer.stop()
		return false
	poll_timer.stop()
	_report(result)
	return true


## Starts an export and waits for it, blocking; returns true when it succeeded.
## For the smoke test and scripts; the editor itself never waits.
func export_and_wait() -> bool:
	if not export_track():
		return false
	var waited := 0
	while not poll_export():
		if waited >= WAIT_LIMIT_MS:
			return false
		OS.delay_msec(WAIT_STEP_MS)
		waited += WAIT_STEP_MS
	return last_ok


## Shows an export's result: remembers the folder and id on success, sets the
## status line, and sends `exported` with the message for the status bar, plus
## any note from the export (such as a grid cut down to fit a short straight).
func _report(result: Dictionary) -> void:
	var ok: bool = result["ok"]
	var message: String = result["message"]
	var note: String = result.get("note", "")
	var time := Time.get_time_string_from_system()
	if ok:
		remember(Preferences.KEY_EXPORT_FOLDER, out_dir.text)
		remember(Preferences.KEY_TRACK_ID, track_id.text)
		# Keep them with the track too, so a re-export after reopening it reuses them.
		session.set_export_target(track_id.text, out_dir.text)
		_synced_target = [track_id.text, out_dir.text]
		if _blender_packet:
			message = BLENDER_DONE_TEXT % message
		else:
			message = "Exported to %s\nCopy that folder into assettocorsa/content/tracks." % message
		if not note.is_empty():
			message += "\n" + note
		_show_status(EXPORTED_TEXT % time)
		_show_failure("")
	else:
		_show_status(FAILED_TEXT % time)
		_show_failure(message)
		failure_details = DETAILS_TEXT % [export_status.text, message]
		message = "Export failed: %s" % message
	last_ok = ok
	exported.emit(ok, message)


## Shows `text` on the export status line.
func _show_status(text: String) -> void:
	export_status.text = text
	export_status.visible = true


## Shows why an export failed under the status line, with the copy button; an empty
## `reason` hides both (the next export started or worked).
func _show_failure(reason: String) -> void:
	failure_reason.text = reason
	failure_reason.visible = not reason.is_empty()
	copy_button.visible = not reason.is_empty()


## Puts the last failure's details (when and why) on the clipboard.
func copy_failure_details() -> void:
	DisplayServer.clipboard_set(failure_details)

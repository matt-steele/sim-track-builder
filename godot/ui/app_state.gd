## Keeps the state the user left the app in, so it opens the same way: the track,
## the map view (pan, zoom, rotation) and the window's size and position.
## The track is saved shortly after each edit (so a pause or a crash loses at most
## a second of work) and once more when the window is closed; `restore` loads it
## back at start. Saves go to a `.stbtrack` file in `storage_dir`, never anywhere
## the user chose, so autosaving cannot overwrite their own files.
extends Node

const Preferences := preload("res://ui/preferences.gd")
const WindowState := preload("res://ui/window_state.gd")

## Name of the autosave file inside the storage folder.
const AUTOSAVE_FILE := "autosave.stbtrack"
## Default folder for app-owned files.
const DEFAULT_DIR := "user://"
## Seconds after the last edit before the track is saved, so a slider drag saves once.
const AUTOSAVE_DELAY_S := 1.0

## Whether the app keeps and restores state. The test runners turn this off so
## tests never touch the real user's files.
static var enabled := true

## The track being kept; set by the owner before use.
var session: TrackSession
## Where the view and window state are kept (ui/preferences.gd), the map view with a
## `camera` and `restore_camera`, and the window; all set by the owner before use.
var prefs: RefCounted
var view: Control
var window: Window
## Full path of the autosave file.
var autosave_path: String
var _timer := Timer.new()


func _init(storage_dir := DEFAULT_DIR) -> void:
	autosave_path = storage_dir.path_join(AUTOSAVE_FILE)
	_timer.one_shot = true
	_timer.wait_time = AUTOSAVE_DELAY_S
	_timer.timeout.connect(save)
	add_child(_timer)


## An AppState for the given parts, ready to `restore` once added to the tree.
static func create(track: TrackSession, preferences: RefCounted, map_view: Control, app_window: Window) -> Node:
	var state: Node = load("res://ui/app_state.gd").new()
	state.session = track
	state.prefs = preferences
	state.view = map_view
	state.window = app_window
	return state


## Loads the saved window, track and map view. Returns true if a track was restored;
## the view then keeps its saved camera, otherwise the caller should fit the track.
func restore() -> bool:
	if prefs != null and window != null:
		WindowState.apply(window, prefs.get_value(Preferences.KEY_WINDOW))
	if not FileAccess.file_exists(autosave_path) or session.open_file(autosave_path) != "":
		return false
	if prefs != null and view != null:
		view.restore_camera(prefs.get_value(Preferences.KEY_CAMERA))
	return true


## Writes the track, and the view and window state, to disk. Returns true if the track was saved.
func save() -> bool:
	if prefs != null:
		if view != null:
			prefs.put_value(Preferences.KEY_CAMERA, view.camera.to_dict())
		if window != null:
			prefs.put_value(Preferences.KEY_WINDOW, WindowState.capture(window))
		prefs.save_file()
	return session.save_file(autosave_path, "") == ""


## Called after every edit: restarts the countdown to the next autosave.
func schedule() -> void:
	_timer.start()


## Saves immediately when the window is asked to close, so the last edits are kept.
func _notification(what: int) -> void:
	if what == NOTIFICATION_WM_CLOSE_REQUEST and session != null:
		save()

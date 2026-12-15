## Unit tests for ui/app_state.gd.
extends "res://tests/unit_test.gd"

const AppState := preload("res://ui/app_state.gd")
const Preferences := preload("res://ui/preferences.gd")
const TrackView := preload("res://ui/track_view.gd")
const Helpers := preload("res://tests/helpers.gd")


## An app state for `track` that stores its files in `folder`, with preferences there too.
func _state(track: TrackSession, folder: String, view: Control = null) -> Node:
	var prefs: RefCounted = Preferences.new(folder.path_join("prefs.cfg"))
	var state: Node = add(AppState.create(track, prefs, view, null))
	state.autosave_path = folder.path_join(AppState.AUTOSAVE_FILE)
	return state


func test_restore_without_a_saved_track_reports_false() -> void:
	var folder := Helpers.temp_folder("state-none")
	check(not _state(TrackSession.new(), folder).restore(), "restored nothing")
	Helpers.remove_folder(folder)


func test_save_then_restore_brings_the_track_back() -> void:
	var folder := Helpers.temp_folder("state-roundtrip")
	var saved := Helpers.stadium()
	check(_state(saved, folder).save(), "not saved")
	var fresh := TrackSession.new()
	check(_state(fresh, folder).restore(), "not restored")
	check_near(fresh.length_m(), saved.length_m(), "length")
	Helpers.remove_folder(folder)


func test_the_map_camera_is_saved_and_restored() -> void:
	var folder := Helpers.temp_folder("state-camera")
	var view: Control = add(TrackView.new())
	view.camera.scale = 3.5
	view.camera.offset = Vector2(12, 34)
	view.camera.angle = 0.7
	_state(Helpers.stadium(), folder, view).save()
	var other: Control = add(TrackView.new())
	var second := _state(TrackSession.new(), folder, other)
	# A new run starts by reading the preferences file, as main.gd does.
	second.prefs.load_file()
	check(second.restore(), "not restored")
	check_near(other.camera.scale, 3.5, "scale")
	check(other.camera.offset == Vector2(12, 34), "offset")
	check_near(other.camera.angle, 0.7, "angle")
	Helpers.remove_folder(folder)


func test_schedule_starts_the_autosave_countdown() -> void:
	var state := _state(TrackSession.new(), Helpers.temp_folder("state-timer"))
	check(state._timer.is_stopped(), "timer running early")
	state.schedule()
	check(not state._timer.is_stopped() and state._timer.wait_time == AppState.AUTOSAVE_DELAY_S, "timer not started")
	Helpers.remove_folder(state.autosave_path.get_base_dir())


func test_the_window_is_saved_with_the_track() -> void:
	var folder := Helpers.temp_folder("state-window")
	var window := Window.new()
	window.size = Vector2i(900, 650)
	var state := _state(TrackSession.new(), folder)
	state.window = window
	state.save()
	check(state.prefs.get_value(Preferences.KEY_WINDOW)["size"] == Vector2i(900, 650), "window not saved")
	window.free()
	Helpers.remove_folder(folder)


func test_close_request_saves_the_track() -> void:
	var folder := Helpers.temp_folder("state-close")
	var state := _state(Helpers.stadium(), folder)
	state.notification(Node.NOTIFICATION_WM_CLOSE_REQUEST)
	check(FileAccess.file_exists(state.autosave_path), "not saved on close")
	Helpers.remove_folder(folder)


func test_the_runner_turns_persistence_off() -> void:
	check(AppState.enabled == false, "tests must run with persistence off")

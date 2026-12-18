## Unit tests for ui/file_actions.gd.
extends "res://tests/unit_test.gd"

const FileActions := preload("res://ui/file_actions.gd")
const Helpers := preload("res://tests/helpers.gd")


## File actions and a list that records their fit requests.
func _actions(fits: Array, prefs: RefCounted = null) -> VBoxContainer:
	var actions: VBoxContainer = add(FileActions.new())
	actions.prefs = prefs
	actions.setup(TrackSession.new())
	actions.fit_requested.connect(func() -> void: fits.append(true))
	return actions


func test_build_makes_the_dialogs_and_starts_untitled() -> void:
	var actions := _actions([])
	check(actions.open_dialog.file_mode == FileDialog.FILE_MODE_OPEN_FILE, "open dialog")
	check(actions.save_dialog.file_mode == FileDialog.FILE_MODE_SAVE_FILE, "save dialog")
	check(actions.open_dialog.filters.size() == 1, "filter")
	check(actions.file_name() == FileActions.UNTITLED and actions.recent_files().is_empty(), "untitled")


func test_setup_dialog_configures_and_adds() -> void:
	var actions := _actions([])
	var dialog := FileDialog.new()
	actions._setup_dialog(dialog, FileDialog.FILE_MODE_OPEN_DIR, func(_p: String) -> void: pass)
	check(dialog.get_parent() == actions and dialog.access == FileDialog.ACCESS_FILESYSTEM, "dialog")


func test_show_dialogs_pop_them_up() -> void:
	var actions := _actions([])
	actions.show_open()
	check(actions.open_dialog.visible, "open not shown")
	actions.open_dialog.hide()
	actions.show_save_as()
	check(actions.save_dialog.visible, "save not shown")
	check(actions.open_place.dialog == actions.open_dialog and actions.save_place.dialog == actions.save_dialog, "places")
	actions.save_dialog.hide()


func test_undo_and_redo() -> void:
	var actions := _actions([])
	check(not actions.undo() and not actions.redo(), "nothing to undo")
	actions.session.append("straight")
	check(actions.undo() and actions.session.element_count() == 3, "undo")
	check(actions.redo() and actions.session.element_count() == 4, "redo")


func test_save_and_open_file_track_the_current_file() -> void:
	var fits := []
	var actions := _actions(fits)
	var dir := Helpers.temp_folder("file-actions")
	var path := dir.path_join("Named.stbtrack")
	check(actions.save_file(path) and actions.file_name() == "Named.stbtrack", "save")
	check(actions.open_file(path) and actions.session.track_name() == "Named", "open takes the file name")
	check(not actions.open_file(dir.path_join("missing.stbtrack")), "missing file opened")
	check(actions.current_path == path, "a failed open keeps the file")
	check(fits.size() == 1, "fit requests: %d" % fits.size())
	Helpers.remove_folder(dir)


func test_save_writes_back_or_asks_while_untitled() -> void:
	var actions := _actions([])
	check(not actions.save() and actions.save_dialog.visible, "untitled save should ask")
	actions.save_dialog.hide()
	var dir := Helpers.temp_folder("file-actions-save")
	actions.save_file(dir.path_join("a.stbtrack"))
	actions.session.append("straight")
	check(actions.save(), "save to the current file")
	check(not actions.save_dialog.visible, "asked again")
	Helpers.remove_folder(dir)


func test_new_track_and_presets_are_untitled_and_fit() -> void:
	var fits := []
	var actions := _actions(fits)
	actions.current_path = "/x/old.stbtrack"
	check(actions.load_preset(0) and fits.size() == 1, "preset")
	check(actions.file_name() == TrackSession.preset_names()[0], "preset shows its own name, not the old file")
	check(not actions.load_preset(99), "bad preset")
	actions.current_path = "/x/old.stbtrack"
	check(actions.new_track() and fits.size() == 2 and actions.current_path == "", "new track")
	check(actions.session.element_count() == 3, "not the default track")
	check(actions.undo() and actions.session.track_name() == TrackSession.preset_names()[0], "new track not undoable")


func test_forget_file_makes_save_ask_instead_of_overwriting() -> void:
	var actions := _actions([])
	actions.current_path = "/x/old.stbtrack"
	actions.forget_file()
	check(actions.current_path == "", "file not forgotten")
	check(not actions.save(), "save must open Save as, not write the old file")


func test_prefs_remember_folders_recent_files_and_the_current_file() -> void:
	var folder := Helpers.temp_folder("actions-prefs")
	var prefs: RefCounted = FileActions.Preferences.new(folder.path_join("p.cfg"))
	var actions := _actions([], prefs)
	actions.session = Helpers.stadium()
	var track := folder.path_join("t.stbtrack")
	check(actions.save_file(track), "save failed")
	check(prefs.get_text(FileActions.Preferences.KEY_SAVE_FOLDER) == folder, "save folder not remembered")
	check(actions.open_file(track), "open failed")
	check(prefs.get_text(FileActions.Preferences.KEY_OPEN_FOLDER) == folder, "open folder not remembered")
	check(actions.recent_files() == PackedStringArray([track]), "recent %s" % actions.recent_files())
	actions._start_in(actions.open_dialog, FileActions.Preferences.KEY_OPEN_FOLDER)
	check(actions.open_dialog.current_dir.trim_suffix("/") == folder.trim_suffix("/"), "dialog folder")
	var again := _actions([], prefs)
	check(again.current_path == track, "current file not restored")
	Helpers.remove_folder(folder)


func test_a_save_says_so_and_a_failed_save_does_not() -> void:
	var actions := _actions([])
	var saved := []
	actions.saved.connect(func(path: String) -> void: saved.append(path))
	var dir := Helpers.temp_folder("file-actions-saved")
	var path := dir.path_join("S.stbtrack")
	check(actions.save_file(path) and saved == [path], "saved signal: %s" % [saved])
	check(not actions.save_file(dir.path_join("no/such/folder/x.stbtrack")) and saved.size() == 1, "failed save announced")
	Helpers.remove_folder(dir)


func test_dialogs_start_in_the_track_folder_then_the_last_folder_then_documents() -> void:
	var folder := Helpers.temp_folder("actions-start")
	var other := Helpers.temp_folder("actions-start-other")
	var key: String = FileActions.Preferences.KEY_OPEN_FOLDER
	var prefs: RefCounted = FileActions.Preferences.new(folder.path_join("p.cfg"))
	var actions := _actions([], prefs)
	# Nothing known: the Documents folder.
	check(actions.start_folder(key) == OS.get_system_dir(OS.SYSTEM_DIR_DOCUMENTS), "documents")
	# A remembered folder beats Documents; one that is gone is skipped.
	prefs.set_text(key, other)
	check(actions.start_folder(key) == other, "remembered folder")
	prefs.set_text(key, other.path_join("gone"))
	check(actions.start_folder(key) == OS.get_system_dir(OS.SYSTEM_DIR_DOCUMENTS), "missing folder")
	# The track's own folder beats both.
	actions.current_path = folder.path_join("t.stbtrack")
	prefs.set_text(key, other)
	check(actions.start_folder(key) == folder, "track folder")
	Helpers.remove_folder(folder)
	Helpers.remove_folder(other)


func test_file_name_prefers_the_file_then_the_track_name_then_untitled() -> void:
	var actions := _actions([])
	check(actions.file_name() == FileActions.UNTITLED, "nothing to show: %s" % actions.file_name())
	actions.load_preset(0)
	check(actions.file_name() == actions.session.track_name(), "track name without a file")
	actions.current_path = "/x/saved.stbtrack"
	check(actions.file_name() == "saved.stbtrack", "the file wins")

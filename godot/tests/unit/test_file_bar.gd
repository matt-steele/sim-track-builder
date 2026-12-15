## Unit tests for ui/file_bar.gd.
extends "res://tests/unit_test.gd"

const FileBar := preload("res://ui/file_bar.gd")
const Helpers := preload("res://tests/helpers.gd")


## A file bar and a list that records its fit requests.
func _bar(fits: Array) -> VBoxContainer:
	var bar: VBoxContainer = add(FileBar.new())
	bar.setup(TrackSession.new())
	bar.fit_requested.connect(func() -> void: fits.append(true))
	return bar


func test_build_makes_buttons_presets_and_dialogs() -> void:
	var bar := _bar([])
	check(bar.presets.get_popup().item_count == TrackSession.preset_names().size(), "presets")
	check(bar.open_dialog.file_mode == FileDialog.FILE_MODE_OPEN_FILE, "open dialog")
	check(bar.save_dialog.file_mode == FileDialog.FILE_MODE_SAVE_FILE, "save dialog")
	check(bar.open_dialog.filters.size() == 1, "filter")


func test_setup_dialog_configures_and_adds() -> void:
	var bar := _bar([])
	var dialog := FileDialog.new()
	bar._setup_dialog(dialog, FileDialog.FILE_MODE_OPEN_DIR, func(_p: String) -> void: pass)
	check(dialog.get_parent() == bar and dialog.access == FileDialog.ACCESS_FILESYSTEM, "dialog")


func test_show_dialogs_pop_them_up() -> void:
	var bar := _bar([])
	bar._show_open()
	check(bar.open_dialog.visible, "open not shown")
	bar.open_dialog.hide()
	bar._show_save()
	check(bar.save_dialog.visible, "save not shown")
	bar.save_dialog.hide()


func test_undo_and_redo() -> void:
	var bar := _bar([])
	check(not bar.undo() and not bar.redo(), "nothing to undo")
	bar.session.append("straight")
	check(bar.undo() and bar.session.element_count() == 3, "undo")
	check(bar.redo() and bar.session.element_count() == 4, "redo")


func test_save_and_open_file() -> void:
	var fits := []
	var bar := _bar(fits)
	var dir := Helpers.temp_folder("file-bar")
	var path := dir.path_join("Named.stbtrack")
	check(bar.save_file(path), "save")
	check(bar.open_file(path) and bar.session.track_name() == "Named", "open takes the file name")
	check(not bar.open_file(dir.path_join("missing.stbtrack")), "missing file opened")
	check(fits.size() == 1, "fit requests: %d" % fits.size())
	Helpers.remove_folder(dir)


func test_load_preset_fits() -> void:
	var fits := []
	var bar := _bar(fits)
	check(bar.load_preset(0) and fits.size() == 1, "preset")
	check(not bar.load_preset(99), "bad preset")


func test_refresh_enables_undo_and_redo() -> void:
	var bar := _bar([])
	check(bar.undo_button.disabled and bar.redo_button.disabled, "enabled at start")
	bar.session.append("straight")
	bar.refresh()
	check(not bar.undo_button.disabled, "undo disabled")

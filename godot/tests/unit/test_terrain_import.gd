## Unit tests for ui/terrain_import.gd.
extends "res://tests/unit_test.gd"

const TerrainImport := preload("res://ui/terrain_import.gd")
const PanelScript := preload("res://ui/panel.gd")
const Helpers := preload("res://tests/helpers.gd")


const Preferences := preload("res://ui/preferences.gd")


## Preferences kept in a file in `folder`.
func _prefs(folder: String) -> RefCounted:
	return Preferences.new(folder.path_join("prefs.cfg"))


## A section on `session`, with the outcomes of its edits collected in `errors`.
func _section(session: TrackSession, errors: Array[String]) -> VBoxContainer:
	var section: VBoxContainer = add(TerrainImport.new())
	section.build(session, Callable(PanelScript, "heading"))
	section.edit_done.connect(func(e: String) -> void: errors.append(e))
	section.refresh()
	return section


func test_a_plain_track_has_no_ground_and_greyed_out_alignment() -> void:
	var errors: Array[String] = []
	var section := _section(Helpers.stadium(), errors)
	check(section.summary.text == section.NONE_TEXT, "summary: %s" % section.summary.text)
	check(section.import_button.text == section.IMPORT_TEXT and section.remove_button.disabled, "buttons")
	check(not section.datum_spin.editable and not section.east_spin.editable, "alignment editable")


func test_import_needs_the_tracks_place() -> void:
	var errors: Array[String] = []
	var section := _section(Helpers.stadium(), errors)
	check(not section.import_file(Helpers.hills_tiff()), "imported with no place")
	check(errors.size() == 1 and "place" in errors[0], "reason: %s" % [errors])


func test_importing_shows_the_ground_and_remembers_the_folder() -> void:
	var errors: Array[String] = []
	var section := _section(Helpers.placed_stadium(), errors)
	var folder := Helpers.temp_folder("ground-prefs")
	var prefs := _prefs(folder)
	section.prefs_source = func() -> RefCounted: return prefs
	check(section.import_file(Helpers.hills_tiff()), "refused: %s" % [errors])
	check(section.summary.text.begins_with("hills-45n-7e.tif"), "summary: %s" % section.summary.text)
	check("100%" in section.summary.text, "coverage: %s" % section.summary.text)
	check(section.import_button.text == section.REPLACE_TEXT and not section.remove_button.disabled, "buttons")
	check(section.datum_spin.editable, "alignment greyed out")
	check(prefs.folder(section.FOLDER_KEY, "") == Helpers.hills_tiff().get_base_dir(), "folder")
	Helpers.remove_folder(folder)
	var datum: float = section.session.imported_ground()["datum"]
	check(is_equal_approx(section.datum_spin.metric_value(), datum), "base height shown")


func test_alignment_is_applied_and_refused_values_are_put_back() -> void:
	var errors: Array[String] = []
	var section := _section(Helpers.placed_stadium(), errors)
	section.import_file(Helpers.hills_tiff())
	section.east_spin.show_metric(12.0)
	section.north_spin.show_metric(-8.0)
	check(section.align(), "refused: %s" % [errors])
	var ground: Dictionary = section.session.imported_ground()
	check(is_equal_approx(ground["shift_east"], 12.0) and is_equal_approx(ground["shift_north"], -8.0), "shift")
	section.datum_spin.min_value = -1e9
	section.datum_spin.set_value_no_signal(-1e8)
	check(not section.align(), "accepted a base height far below the sea")
	check(is_equal_approx(section.datum_spin.metric_value(), ground["datum"]), "box not put back")


func test_remove_and_a_bad_file() -> void:
	var errors: Array[String] = []
	var section := _section(Helpers.placed_stadium(), errors)
	section.import_file(Helpers.hills_tiff())
	check(section.remove(), "not removed")
	check(section.session.imported_ground().is_empty(), "still there")
	check(not section.import_file("/no/such/ground.tif"), "imported nothing")
	check("cannot open" in errors[-1], "reason: %s" % [errors])


func test_show_dialog_opens_in_the_remembered_folder() -> void:
	var errors: Array[String] = []
	var section := _section(Helpers.stadium(), errors)
	var folder := Helpers.temp_folder("ground-dialog")
	var prefs := _prefs(folder)
	prefs.set_text(section.FOLDER_KEY, folder)
	section.prefs_source = func() -> RefCounted: return prefs
	section.show_dialog()
	check(section.dialog.visible, "dialog hidden")
	check(section.dialog.current_dir.simplify_path() == folder.simplify_path(), "folder: %s" % section.dialog.current_dir)
	section.dialog.hide()
	Helpers.remove_folder(folder)

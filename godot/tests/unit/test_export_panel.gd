## Unit tests for ui/export_panel.gd.
extends "res://tests/unit_test.gd"

const ExportPanel := preload("res://ui/export_panel.gd")
const Helpers := preload("res://tests/helpers.gd")


## An export panel for `s` and a list that records its results.
func _panel(s: TrackSession, seen: Array) -> VBoxContainer:
	var panel: VBoxContainer = add(ExportPanel.new())
	panel.setup(s)
	panel.exported.connect(func(ok: bool, m: String) -> void: seen.append([ok, m]))
	return panel


func test_build_fills_defaults() -> void:
	var panel := _panel(TrackSession.new(), [])
	check(panel.track_id.text == panel.DEFAULT_ID and panel.out_dir.text != "", "defaults")
	check(panel.timer.one_shot and panel.timer.wait_time == panel.LIVE_DELAY_S, "timer")
	check(panel.dialog.is_inside_tree(), "dialog")


func test_add_labelled_adds_label_and_field() -> void:
	var panel := _panel(TrackSession.new(), [])
	var count := panel.get_child_count()
	panel._add_labelled("X", LineEdit.new())
	check(panel.get_child_count() == count + 2, "not added")


func test_default_folder_is_never_empty() -> void:
	check(ExportPanel.default_folder() != "", "empty folder")


func test_on_edited_starts_the_timer_only_when_live() -> void:
	var panel := _panel(TrackSession.new(), [])
	panel.on_edited()
	check(panel.timer.is_stopped(), "timer started while not live")
	panel.live.button_pressed = true
	panel.on_edited()
	check(not panel.timer.is_stopped(), "timer not started")
	panel.timer.stop()


func test_export_track_reports_success_and_failure() -> void:
	var seen := []
	var open := _panel(TrackSession.new(), seen)
	check(not open.export_track(), "open layout exported")
	var dir := Helpers.temp_folder("export")
	var panel := _panel(Helpers.stadium(), seen)
	panel.out_dir.text = dir
	panel.track_id.text = "unit_track"
	check(panel.export_track(), "export failed: %s" % [seen])
	check(seen[0][1].begins_with("Export failed") and seen[1][1].begins_with("Exported to"), "messages %s" % [seen])
	check(FileAccess.file_exists(dir.path_join("unit_track/unit_track.kn5")), "kn5 missing")
	Helpers.remove_folder(dir)


func test_export_track_adds_the_note_for_a_short_straight() -> void:
	var seen := []
	var s := Helpers.stadium()
	s.set_field(0, "lengthM", 60.0)
	s.set_field(2, "lengthM", 60.0)
	var dir := Helpers.temp_folder("export-short")
	var panel := _panel(s, seen)
	panel.out_dir.text = dir
	panel.track_id.text = "short_track"
	check(panel.export_track(), "export failed: %s" % [seen])
	check(seen[0][1].contains("grid slots"), "no note: %s" % [seen])
	Helpers.remove_folder(dir)


func test_export_remembers_the_folder_and_id_and_the_next_panel_starts_there() -> void:
	var folder := Helpers.temp_folder("export-prefs")
	var prefs: RefCounted = ExportPanel.Preferences.new(folder.path_join("p.cfg"))
	var panel: VBoxContainer = add(ExportPanel.new())
	panel.prefs = prefs
	panel.setup(Helpers.stadium())
	panel.out_dir.text = folder
	panel.track_id.text = "remembered_id"
	check(panel.export_track(), "export failed")
	var next: VBoxContainer = add(ExportPanel.new())
	next.prefs = prefs
	next.setup(TrackSession.new())
	check(next.out_dir.text == folder and next.track_id.text == "remembered_id", "defaults not remembered")
	Helpers.remove_folder(folder)

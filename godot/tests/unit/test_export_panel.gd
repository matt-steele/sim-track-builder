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
	check(panel.track_id.text == TrackSession.default_track_id() and panel.out_dir.text != "", "defaults")
	check(not panel.id_hint.visible and not panel.fix_button.visible, "default id flagged")
	check(panel.timer.one_shot and panel.timer.wait_time == panel.LIVE_DELAY_S, "timer")
	check(panel.dialog.is_inside_tree(), "dialog")


func test_add_labelled_adds_label_and_field() -> void:
	var panel := _panel(TrackSession.new(), [])
	var count: int = panel.destination.get_child_count()
	panel._add_labelled("X", LineEdit.new())
	check(panel.destination.get_child_count() == count + 2, "not added")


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


func test_set_folder_fills_the_field_and_says_so() -> void:
	var panel := _panel(TrackSession.new(), [])
	var seen := []
	panel.folder_changed.connect(func() -> void: seen.append(panel.out_dir.text))
	panel.set_folder("/tmp/chosen")
	check(panel.out_dir.text == "/tmp/chosen" and seen == ["/tmp/chosen"], "set_folder %s" % [seen])


func test_export_and_wait_reports_success_and_failure() -> void:
	var seen := []
	var open := _panel(TrackSession.new(), seen)
	check(not open.export_and_wait(), "open layout exported")
	var dir := Helpers.temp_folder("export")
	var panel := _panel(Helpers.stadium(), seen)
	panel.out_dir.text = dir
	panel.track_id.text = "unit_track"
	check(panel.export_and_wait(), "export failed: %s" % [seen])
	check(seen[0][1].begins_with("Export failed") and seen[1][1].begins_with("Exported to"), "messages %s" % [seen])
	check(FileAccess.file_exists(dir.path_join("unit_track/unit_track.kn5")), "kn5 missing")
	Helpers.remove_folder(dir)


func test_export_and_wait_adds_the_note_for_a_short_straight() -> void:
	var seen := []
	var s := Helpers.stadium()
	s.set_field(0, "lengthM", 60.0)
	s.set_field(2, "lengthM", 60.0)
	var dir := Helpers.temp_folder("export-short")
	var panel := _panel(s, seen)
	panel.out_dir.text = dir
	panel.track_id.text = "short_track"
	check(panel.export_and_wait(), "export failed: %s" % [seen])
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
	check(panel.export_and_wait(), "export failed")
	var next: VBoxContainer = add(ExportPanel.new())
	next.prefs = prefs
	next.setup(TrackSession.new())
	check(next.out_dir.text == folder and next.track_id.text == "remembered_id", "defaults not remembered")
	Helpers.remove_folder(folder)


func test_check_id_flags_a_bad_id_and_tells_the_dialog() -> void:
	var panel := _panel(TrackSession.new(), [])
	var seen_ok := []
	panel.id_checked.connect(func(ok: bool) -> void: seen_ok.append(ok))
	panel.track_id.text = "My Track"
	check(not panel.check_id(), "bad id passed")
	check(panel.id_hint.visible and panel.id_hint.text.contains("a-z, 0-9 and _"), "hint %s" % panel.id_hint.text)
	check(panel.fix_button.visible and panel.fix_button.text == panel.FIX_TEXT % "my_track", "fix %s" % panel.fix_button.text)
	check(not seen_ok[-1], "bad id reported as fine")
	panel.track_id.text = "my_track"
	check(panel.check_id() and not panel.id_hint.visible and seen_ok[-1], "good id flagged")


func test_typing_rechecks_the_id() -> void:
	var panel := _panel(TrackSession.new(), [])
	panel.track_id.text = "x".repeat(40)
	panel.track_id.text_changed.emit(panel.track_id.text)
	check(panel.id_hint.visible and panel.id_hint.text.contains("at most 32"), "hint %s" % panel.id_hint.text)


func test_use_suggested_id_fixes_the_id() -> void:
	var panel := _panel(TrackSession.new(), [])
	panel.track_id.text = "Mugello-GP v2"
	panel.use_suggested_id()
	check(panel.track_id.text == "mugello_gp_v2", "got %s" % panel.track_id.text)
	check(not panel.fix_button.visible, "still flagged")


func test_a_remembered_bad_id_is_shown_with_its_fix() -> void:
	# An id remembered before the rule (T-069) is kept, flagged, not silently changed.
	var folder := Helpers.temp_folder("export-old-id")
	var prefs: RefCounted = ExportPanel.Preferences.new(folder.path_join("p.cfg"))
	prefs.set_text(ExportPanel.Preferences.KEY_TRACK_ID, "Old-Track")
	var panel: VBoxContainer = add(ExportPanel.new())
	panel.prefs = prefs
	panel.setup(TrackSession.new())
	check(panel.track_id.text == "Old-Track" and panel.fix_button.visible, "not flagged")
	Helpers.remove_folder(folder)


func test_export_refuses_a_bad_id_with_the_suggestion() -> void:
	# The core enforces the rule too, so a live re-export with a bad id fails clearly.
	var seen := []
	var dir := Helpers.temp_folder("export-bad-id")
	var panel := _panel(Helpers.stadium(), seen)
	panel.out_dir.text = dir
	panel.track_id.text = "Bad Id"
	check(not panel.export_and_wait(), "bad id exported")
	check(seen[0][1].contains("try \"bad_id\""), "message %s" % [seen])
	check(not DirAccess.dir_exists_absolute(dir.path_join("Bad Id")), "folder written")
	Helpers.remove_folder(dir)


func test_export_track_runs_in_the_background_and_poll_reports_it() -> void:
	var seen := []
	var dir := Helpers.temp_folder("export-bg")
	var panel := _panel(Helpers.stadium(), seen)
	panel.out_dir.text = dir
	panel.track_id.text = "bg_track"
	check(panel.export_track(), "did not start")
	# Started, not finished: the status says so and the poll timer runs.
	check(panel.export_status.visible and panel.export_status.text == panel.EXPORTING_TEXT, "status %s" % panel.export_status.text)
	check(not panel.poll_timer.is_stopped(), "not polling")
	var waited := 0
	while not panel.poll_export() and waited < panel.WAIT_LIMIT_MS:
		OS.delay_msec(panel.WAIT_STEP_MS)
		waited += panel.WAIT_STEP_MS
	check(panel.poll_timer.is_stopped(), "still polling")
	check(panel.last_ok and seen.size() == 1 and seen[0][1].begins_with("Exported to"), "result %s" % [seen])
	check(panel.export_status.text.begins_with("Exported at"), "status %s" % panel.export_status.text)
	check(FileAccess.file_exists(dir.path_join("bg_track/bg_track.kn5")), "kn5 missing")
	Helpers.remove_folder(dir)


func test_the_blender_packet_runs_in_the_background_and_reports_its_folder() -> void:
	var seen := []
	var dir := Helpers.temp_folder("export-packet")
	var panel := _panel(Helpers.stadium(), seen)
	panel.out_dir.text = dir
	panel.track_id.text = "packet_track"
	check(panel.export_blender_packet(), "did not start")
	check(panel.export_status.text == panel.EXPORTING_TEXT and not panel.poll_timer.is_stopped(), "not running")
	var waited := 0
	while not panel.poll_export() and waited < panel.WAIT_LIMIT_MS:
		OS.delay_msec(panel.WAIT_STEP_MS)
		waited += panel.WAIT_STEP_MS
	check(panel.last_ok and seen.size() == 1, "result %s" % [seen])
	check(seen[0][1].begins_with("Exported the Blender Toolkit packet to"), "message %s" % [seen])
	check(FileAccess.file_exists(dir.path_join("packet_track_blender/packet_track.stb-intermediate.json")), "contract missing")
	check(FileAccess.file_exists(dir.path_join("packet_track_blender/SHA256SUMS")), "checksums missing")
	# A track export afterwards reads as a track again.
	check(panel.export_and_wait() and seen[1][1].begins_with("Exported to"), "message %s" % [seen])
	Helpers.remove_folder(dir)


func test_the_blender_packet_with_no_folder_fails_at_once() -> void:
	var seen := []
	var panel := _panel(Helpers.stadium(), seen)
	panel.out_dir.text = ""
	check(not panel.export_blender_packet(), "started with no folder")
	check(panel.poll_timer.is_stopped(), "polling with nothing running")
	check(seen.size() == 1 and seen[0][1].contains("choose a folder"), "message %s" % [seen])


func test_export_track_with_no_folder_fails_at_once() -> void:
	var seen := []
	var panel := _panel(Helpers.stadium(), seen)
	panel.out_dir.text = ""
	check(not panel.export_track(), "started with no folder")
	check(panel.poll_timer.is_stopped(), "polling with nothing running")
	check(seen.size() == 1 and seen[0][1].contains("choose a folder"), "message %s" % [seen])
	check(panel.export_status.text.begins_with("Export failed at"), "status %s" % panel.export_status.text)


func test_poll_export_with_nothing_running_stops_polling() -> void:
	var panel := _panel(TrackSession.new(), [])
	panel.poll_timer.start()
	check(not panel.poll_export(), "reported a result")
	check(panel.poll_timer.is_stopped(), "still polling")


func test_report_and_show_status_set_the_status_line() -> void:
	var seen := []
	var panel := _panel(TrackSession.new(), seen)
	panel._show_status("x")
	check(panel.export_status.visible and panel.export_status.text == "x", "status")
	panel._report({"ok": false, "message": "why", "note": ""})
	check(not panel.last_ok and seen[0] == [false, "Export failed: why"], "failure %s" % [seen])
	check(panel.failure_reason.visible and panel.failure_reason.text == "why" and panel.copy_button.visible, "reason not shown")
	panel._report({"ok": true, "message": "/tmp/t", "note": "a note"})
	check(panel.last_ok and seen[1][1].ends_with("a note"), "success %s" % [seen])
	check(not panel.failure_reason.visible and not panel.copy_button.visible, "reason left showing")
	check(panel.export_status.text.begins_with("Exported at"), "status %s" % panel.export_status.text)


func test_live_timer_and_poll_timer_are_wired() -> void:
	var panel := _panel(TrackSession.new(), [])
	check(panel.poll_timer.wait_time == panel.POLL_S and panel.poll_timer.is_inside_tree(), "poll timer")
	check(panel.poll_timer.timeout.is_connected(panel.poll_export), "poll timer not wired")
	check(panel.timer.timeout.is_connected(panel.export_track), "live timer not wired")


func test_folder_dialog_opens_through_its_remembered_place() -> void:
	var panel := _panel(TrackSession.new(), [])
	panel.show_folder_dialog()
	check(panel.dialog.visible, "folder dialog not shown")
	check(panel.place.dialog == panel.dialog, "place")
	panel.dialog.hide()


func test_details_group_is_part_of_the_panel_and_passes_edits_on() -> void:
	var seen := []
	var panel := _panel(Helpers.stadium(), seen)
	check(panel.details.get_parent() == panel and panel.details.inputs.size() == 7, "details group")
	panel.details.inputs["city"].text = "Scarperia"
	panel.details.commit("city")
	check(seen.is_empty(), "export result reported for an edit")
	panel.refresh()
	check(panel.details.text_of("city") == "Scarperia", "refresh lost the city")


func test_copy_failure_details_puts_the_time_and_reason_on_the_clipboard() -> void:
	var panel := _panel(TrackSession.new(), [])
	panel._report({"ok": false, "message": "While building the track: area \"Gravel 5\" overlaps", "note": ""})
	# The headless display server has no clipboard, so check the text that would be copied.
	panel.copy_failure_details()
	var copied: String = panel.failure_details
	check(copied.begins_with("Export failed at") and copied.ends_with("overlaps"), "details %s" % copied)


func test_show_failure_shows_and_hides_the_reason_and_copy_button() -> void:
	var panel := _panel(TrackSession.new(), [])
	check(not panel.failure_reason.visible and not panel.copy_button.visible, "shown at start")
	panel._show_failure("because")
	check(panel.failure_reason.visible and panel.copy_button.visible, "not shown")
	panel._show_failure("")
	check(not panel.failure_reason.visible and not panel.copy_button.visible, "not hidden")


func test_a_good_export_is_remembered_with_the_track_and_reused_on_reopen() -> void:
	var dir := Helpers.temp_folder("remember")
	var s := Helpers.stadium()
	var panel := _panel(s, [])
	panel.out_dir.text = dir
	panel.track_id.text = "kept_id"
	check(panel.export_and_wait(), "export failed")
	var saved: Dictionary = s.export_target()
	check(saved["id"] == "kept_id" and saved["folder"] == dir, "not remembered %s" % [saved])
	# Save, then open the file in a fresh session with its own panel.
	var path := dir.path_join("t.stbtrack")
	check(s.save_file(path, "") == "", "save failed")
	var reopened := TrackSession.new()
	var other := _panel(reopened, [])
	check(reopened.open_file(path) == "", "open failed")
	other.refresh()
	check(other.track_id.text == "kept_id" and other.out_dir.text == dir, "not reused: %s %s" % [other.track_id.text, other.out_dir.text])
	Helpers.remove_folder(dir)


func test_sync_target_suggests_an_id_from_a_new_name_and_keeps_typed_text() -> void:
	var dir := Helpers.temp_folder("named")
	var path := dir.path_join("Laguna Seca.stbtrack")
	check(Helpers.stadium().save_file(path, "Laguna Seca") == "", "save failed")
	var s := TrackSession.new()
	var panel := _panel(s, [])
	check(s.open_file(path) == "", "open failed")
	panel.refresh()
	check(panel.track_id.text == TrackSession.suggest_track_id("Laguna Seca"), "id from name: %s" % panel.track_id.text)
	# Typing an id is kept by later refreshes while the name is unchanged.
	panel.track_id.text = "typed"
	panel.refresh()
	check(panel.track_id.text == "typed", "typed id replaced")
	Helpers.remove_folder(dir)

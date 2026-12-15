## Unit tests for ui/layout_panel.gd.
extends "res://tests/unit_test.gd"

const LayoutPanel := preload("res://ui/layout_panel.gd")
const Helpers := preload("res://tests/helpers.gd")


func _panel(s: TrackSession) -> VBoxContainer:
	var panel: VBoxContainer = add(LayoutPanel.new())
	panel.setup(s)
	return panel


func test_build_makes_rows_for_the_layout_fields() -> void:
	var panel := _panel(TrackSession.new())
	check(panel.rows.size() == 2, "rows")


func test_set_layout_field_edits_the_track() -> void:
	var panel := _panel(TrackSession.new())
	check(panel.set_layout_field("rotationDeg", 15.0), "rotate")
	check_near(panel.session.rotation_deg(), 15.0, "rotation")


func test_loop_text_is_always_the_action() -> void:
	check(LayoutPanel.loop_text({"wanted": false, "can_close": true, "closed": false}) == "Close loop", "can close")
	check(LayoutPanel.loop_text({"wanted": false, "can_close": false, "closed": false}) == "Close loop", "far apart still says Close loop")
	check(LayoutPanel.loop_text({"wanted": true, "can_close": false, "closed": false}) == "Open loop", "broken loop")
	check(LayoutPanel.loop_text({"wanted": true, "can_close": true, "closed": true}) == "Open loop", "closed")


func test_gap_text_covers_every_state() -> void:
	var open_far := {"wanted": false, "can_close": false, "closed": false, "gap_m": 5.0, "gap_deg": 12.0}
	check(LayoutPanel.gap_text(open_far).contains("5.0 m") and LayoutPanel.gap_text(open_far).contains("12°"), "far")
	check(LayoutPanel.gap_text(open_far).contains("Close loop adds"), "explains the button")
	check(LayoutPanel.gap_text({"wanted": false, "can_close": true, "closed": false, "gap_m": 0.2, "gap_deg": 0.0}) == "", "meets")
	check(LayoutPanel.gap_text({"wanted": true, "can_close": false, "closed": false, "gap_m": 3.0, "gap_deg": 1.0}).begins_with("Loop no longer closes."), "broken")
	check(LayoutPanel.gap_text({"wanted": true, "can_close": true, "closed": true, "gap_m": 0.0, "gap_deg": 0.0}) == "", "closed")


func test_refresh_and_toggle_loop() -> void:
	var open := _panel(TrackSession.new())
	check(not open.loop_button.disabled and open.length_label.text.contains("open"), "open layout")
	check(open.gap_label.visible, "gap shown while the ends are apart")
	var s := Helpers.stadium()
	s.set_closed(false)
	var panel := _panel(s)
	check(not panel.loop_button.disabled and not panel.gap_label.visible, "cannot close a meeting loop")
	check(panel.toggle_loop() and s.loop_state()["closed"], "not closed")
	panel.refresh()
	check(panel.loop_button.text == "Open loop" and panel.length_label.text.contains("circuit"), "closed text")
	check(panel.toggle_loop() and not s.loop_state()["wanted"], "not opened")


func test_close_loop_joins_far_ends_instead_of_staying_greyed_out() -> void:
	var s := TrackSession.new()
	var panel := _panel(s)
	var count: int = s.element_count()
	var notices: Array[String] = []
	panel.noticed.connect(func(message: String) -> void: notices.append(message))
	check(panel.toggle_loop(), "close loop refused")
	check(s.loop_state()["closed"] and s.element_count() > count, "not joined")
	check(notices.size() == 1 and notices[0].begins_with("Auto-close added"), "no notice")


func test_reverse_direction_flips_the_track_and_undo_restores_it() -> void:
	var s := Helpers.stadium()
	var panel := _panel(s)
	var first: Vector2 = s.edge(TrackSession.EDGE_CENTRE)[1]
	check(panel.reverse_button.text != "", "button label")
	check(panel.reverse_direction(), "reverse refused")
	check(s.edge(TrackSession.EDGE_CENTRE)[1] != first, "direction unchanged")
	check(s.undo() and s.edge(TrackSession.EDGE_CENTRE)[1].is_equal_approx(first), "undo")


func test_auto_close_closes_an_open_layout_and_undo_reopens_it() -> void:
	var s := TrackSession.new()
	var panel := _panel(s)
	var count: int = s.element_count()
	check(panel.auto_close_button.visible and not panel.auto_close_button.disabled, "offered on an open layout")
	check(panel.auto_close(), "auto-close refused")
	check(s.loop_state()["closed"] and s.element_count() > count, "not closed")
	panel.refresh()
	check(not panel.auto_close_button.visible, "still offered on a circuit")
	check(s.undo() and not s.loop_state()["closed"] and s.element_count() == count, "undo")


func test_auto_close_keeps_the_selection_and_says_what_it_added() -> void:
	var s := TrackSession.new()
	var panel := _panel(s)
	s.select(1)
	var notices: Array[String] = []
	panel.noticed.connect(func(message: String) -> void: notices.append(message))
	check(panel.auto_close() and s.selected() == 1, "selection moved")
	check(notices.size() == 1 and notices[0].contains("Undo removes them"), "notice")


func test_auto_close_on_a_meeting_loop_just_closes_it() -> void:
	var s := Helpers.stadium()
	s.set_closed(false)
	var panel := _panel(s)
	var count: int = s.element_count()
	check(panel.auto_close_button.visible and not panel.auto_close_button.disabled, "still offered")
	check(panel.auto_close() and s.loop_state()["closed"] and s.element_count() == count, "added elements")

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


func test_loop_text_covers_every_state() -> void:
	check(LayoutPanel.loop_text({"wanted": false, "can_close": true, "closed": false, "gap_m": 0.2}) == "Close loop", "can close")
	check(LayoutPanel.loop_text({"wanted": false, "can_close": false, "closed": false, "gap_m": 5.0}).contains("5.0 m"), "far")
	check(LayoutPanel.loop_text({"wanted": true, "can_close": false, "closed": false, "gap_m": 3.0}).begins_with("Open loop (ends"), "broken")
	check(LayoutPanel.loop_text({"wanted": true, "can_close": true, "closed": true, "gap_m": 0.0}) == "Open loop", "closed")


func test_refresh_and_toggle_loop() -> void:
	var open := _panel(TrackSession.new())
	check(open.loop_button.disabled and open.length_label.text.contains("open"), "open layout")
	var s := Helpers.stadium()
	s.set_closed(false)
	var panel := _panel(s)
	check(not panel.loop_button.disabled, "cannot close a meeting loop")
	check(panel.toggle_loop() and s.loop_state()["closed"], "not closed")
	panel.refresh()
	check(panel.loop_button.text == "Open loop" and panel.length_label.text.contains("circuit"), "closed text")
	check(panel.toggle_loop() and not s.loop_state()["wanted"], "not opened")


func test_reverse_direction_flips_the_track_and_undo_restores_it() -> void:
	var s := Helpers.stadium()
	var panel := _panel(s)
	var first: Vector2 = s.edge(TrackSession.EDGE_CENTRE)[1]
	check(panel.reverse_button.text != "", "button label")
	check(panel.reverse_direction(), "reverse refused")
	check(s.edge(TrackSession.EDGE_CENTRE)[1] != first, "direction unchanged")
	check(s.undo() and s.edge(TrackSession.EDGE_CENTRE)[1].is_equal_approx(first), "undo")

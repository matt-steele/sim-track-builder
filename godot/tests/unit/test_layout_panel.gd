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
	check(LayoutPanel.gap_text({"wanted": true, "can_close": false, "closed": false, "gap_m": 3.0, "gap_deg": 1.0}).contains("Auto-close"), "broken loop points to Auto-close")
	check(LayoutPanel.gap_text({"wanted": true, "can_close": true, "closed": true, "gap_m": 0.0, "gap_deg": 0.0}) == "", "closed")


func test_shape_text_names_each_kind_of_layout() -> void:
	check(LayoutPanel.shape_text({"closed": true}) == "circuit", "circuit")
	check(LayoutPanel.shape_text({"closed": false}) == "open", "open")
	check(LayoutPanel.shape_text({"closed": false, "point_to_point": true}) == "point-to-point", "point-to-point")


func test_gap_text_on_a_point_to_point_track_tells_only_what_blocks_export() -> void:
	var state := {"wanted": false, "can_close": false, "closed": false, "gap_m": 500.0, "gap_deg": 90.0, "point_to_point": true}
	check(LayoutPanel.gap_text(state) == "", "ends meant to be apart")
	state["problem"] = "the road finishes where it starts"
	check(LayoutPanel.gap_text(state) == "Can't export yet: the road finishes where it starts.", "problem")


func test_point_to_point_switch_opens_the_circuit_and_undo_restores_it() -> void:
	var s := Helpers.stadium()
	var panel := _panel(s)
	check(not panel.point_to_point_box.button_pressed, "starts as a circuit")
	check(panel.point_to_point_box.tooltip_text != "", "explains itself")
	check(panel.set_point_to_point(true), "refused")
	panel.refresh()
	check(s.is_point_to_point() and not s.loop_state()["closed"], "not point-to-point")
	check(panel.point_to_point_box.button_pressed, "switch shows it")
	check(panel.length_label.text.contains("point-to-point"), "length label")
	check(panel.gap_label.visible and panel.gap_label.text.contains("finishes where it starts"), "the opened circuit's ends meet")
	check(not panel.auto_close_button.visible, "no auto-close on a point-to-point track")
	check(s.undo() and s.loop_state()["closed"] and not s.is_point_to_point(), "undo")


func test_edge_line_switch_starts_on_and_undo_restores_it() -> void:
	var s := Helpers.stadium()
	var panel := _panel(s)
	check(panel.edge_lines_box.button_pressed and panel.edge_lines_box.tooltip_text != "", "on by default, explained")
	check(panel.set_edge_lines(false), "refused")
	panel.refresh()
	check(not s.edge_lines() and not panel.edge_lines_box.button_pressed, "turned off")
	check(s.undo() and s.edge_lines(), "undo")
	panel.refresh()
	check(panel.edge_lines_box.button_pressed, "switch follows undo")


func test_road_bridge_rows_edit_the_track_and_follow_undo() -> void:
	var s := Helpers.stadium()
	var panel := _panel(s)
	panel.refresh()
	check(panel.road_bridge_fields.rows.size() == 5, "five bridge rows")
	check(panel.road_tunnel_fields.rows.size() == 3 and panel.road_tunnel_fields.rows.has("tunnelWallM"), "three tunnel rows in their own section")
	check(panel.set_road_bridge_field("tunnelWallM", 1.0), "a tunnel row edits through the same setter")
	check(panel.set_road_bridge_field("pierSpacingM", 12.0), "refused")
	panel.refresh()
	check_near(panel.road_bridge_fields.rows["pierSpacingM"].number.value, 12.0, "row shows the new spacing")
	check(not panel.set_road_bridge_field("pierWidthM", 99.0), "an out-of-range size is refused")
	check(s.undo(), "undo")
	panel.refresh()
	check_near(panel.road_bridge_fields.rows["pierSpacingM"].number.value, 0.0, "row follows undo")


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


## The stadium with 1 km straights, a pit lane on the first and the start on the second.
func _far_pit_session() -> TrackSession:
	var s := Helpers.stadium()
	s.set_field(0, "lengthM", 1000.0)
	s.set_field(2, "lengthM", 1000.0)
	s.add_pit_lane(0)
	s.set_start_element(2)
	return s


func test_a_far_pit_lane_shows_a_warning_and_a_button_that_moves_it() -> void:
	var panel := _panel(Helpers.stadium())
	check(not panel.pit_warning.visible and not panel.pit_to_start_button.visible, "warning on a plain track")
	var s := _far_pit_session()
	panel = _panel(s)
	check(panel.pit_warning.visible and panel.pit_warning.text.begins_with("Pit lane is "), "no warning: %s" % panel.pit_warning.text)
	check(panel.pit_to_start_button.visible and panel.pit_to_start_button.text == panel.PIT_TO_START_TEXT, "no button")
	check(panel.move_pit_to_start(), "move refused")
	panel.refresh()
	check(not panel.pit_warning.visible and not panel.pit_to_start_button.visible, "warning stays after the move")
	s.undo()
	panel.refresh()
	check(panel.pit_warning.visible, "undo does not bring the warning back")


func test_moving_the_pit_lane_without_one_reports_why() -> void:
	var panel := _panel(Helpers.stadium())
	var failures := []
	panel.failed.connect(func(m: String) -> void: failures.append(m))
	check(not panel.move_pit_to_start() and failures.size() == 1, "no reason: %s" % [failures])


func test_split_fields_separates_tunnel_from_bridge() -> void:
	var fields := [{"name": "pierWidthM"}, {"name": "tunnelWallM"}]
	check(LayoutPanel.split_fields(fields, true).size() == 1, "one tunnel field")
	check(LayoutPanel.split_fields(fields, false)[0]["name"] == "pierWidthM", "bridge field kept")


func test_sections_have_dividers_and_headings() -> void:
	var panel := _panel(TrackSession.new())
	var dividers := panel.get_children().filter(func(c: Node) -> bool: return c is HSeparator)
	check(dividers.size() == 3, "dividers over Track width, Bridge and Tunnel")
	check(panel.rows["allWidthsM"].get_parent() == panel, "width row sits in the panel after its divider")


func test_add_section_adds_divider_heading_and_content() -> void:
	var panel := _panel(TrackSession.new())
	var before := panel.get_child_count()
	panel._add_section("X", "tip", Label.new())
	check(panel.get_child_count() == before + 3, "divider, heading, content")

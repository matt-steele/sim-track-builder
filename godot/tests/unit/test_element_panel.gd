## Unit tests for ui/element_panel.gd.
extends "res://tests/unit_test.gd"

const ElementPanel := preload("res://ui/element_panel.gd")


## A panel with element `selected` selected.
func _panel(selected: int) -> VBoxContainer:
	var s := TrackSession.new()
	s.select(selected)
	var panel: VBoxContainer = add(ElementPanel.new())
	panel.setup(s)
	return panel


func test_build_lists_the_kinds() -> void:
	var panel := _panel(1)
	check(panel.kind.item_count == TrackSession.kind_names().size(), "kinds")
	check(panel.auto_length.text != "", "auto length label")


func test_refresh_hides_with_no_selection() -> void:
	check(not _panel(-1).visible, "visible with no selection")


func test_refresh_builds_a_row_per_field() -> void:
	var panel := _panel(1)
	check(panel.visible and panel.title.text == "ELEMENT 2", "title")
	check(panel.rows.size() == 7, "corner rows")
	check(panel.kind.selected == 1, "kind shown")
	check(not panel.auto_length.visible, "corners have no auto length")


func test_refresh_updates_rows_in_place_while_editing() -> void:
	var panel := _panel(1)
	var row: Node = panel.rows["turnDeg"]
	panel.session.set_field(1, "turnDeg", 33.0)
	panel.refresh()
	check(panel.rows["turnDeg"] == row, "row rebuilt during an edit")
	check(row.number.value == 33.0, "value not updated")


func test_rebuild_replaces_rows() -> void:
	var panel := _panel(1)
	panel._rebuild(panel.session.fields(0))
	check(panel.rows.size() == 2 and panel.rows.has("lengthM"), "rows not replaced")


func test_change_kind_and_set_field() -> void:
	var panel := _panel(1)
	check(panel.change_kind(2) and panel.session.kind_name(1) == "chicane", "kind")
	panel.refresh()
	check(panel.rows.has("restriction"), "rows not rebuilt for the new kind")
	check(panel.set_field("restriction", 0.9), "set field")
	check(not panel.set_field("wings", 1.0), "bad field accepted")


func test_set_auto_length_fixes_and_frees_the_length() -> void:
	var panel := _panel(0)
	check(panel.auto_length.visible and panel.auto_length.button_pressed, "auto at start")
	check(panel.set_auto_length(false) and not panel.session.length_is_auto(0), "not fixed")
	check(panel.set_auto_length(true) and panel.session.length_is_auto(0), "not automatic")


func test_start_here_is_shown_on_every_element_of_the_straight_run() -> void:
	var panel := _panel(0)
	check(not panel.session.in_start_run(0), "run before a choice")
	check(panel.set_start_here(true), "not chosen")
	check(panel.session.in_start_run(0) and not panel.session.in_start_run(panel.NO_ELEMENT), "run wrong")


func test_start_here_shows_on_straights_and_picks_the_start() -> void:
	var panel := _panel(0)
	check(panel.start_here.visible and not panel.start_here.button_pressed, "straight, not yet start")
	check(panel.set_start_here(true) and panel.session.start_element() == 0, "not chosen")
	panel.refresh()
	check(panel.start_here.button_pressed, "not shown as chosen")
	check(panel.set_start_here(false) and panel.session.start_element() == panel.NO_ELEMENT, "not cleared")
	panel.session.select(1)
	check(not panel.set_start_here(true), "corner accepted as the start")
	panel.refresh()
	check(not panel.start_here.visible, "shown on a corner")


func test_typing_a_length_unticks_automatic_length() -> void:
	var panel := _panel(0)
	check(panel.auto_length.button_pressed, "auto at start")
	panel.rows[TrackSession.length_field()].number.value = 123.0
	panel.refresh()
	check(not panel.session.length_is_auto(0) and not panel.auto_length.button_pressed, "automatic still ticked")


func test_a_corners_radius_is_typed_in_metres() -> void:
	var panel := _panel(1)
	check(panel.rows.has("radiusM") and not panel.rows.has("tightness"), "radius row")
	panel.rows["radiusM"].number.value = 12.0
	panel.refresh()
	check_near(panel.rows["radiusM"].number.value, 12.0, "radius not kept", 0.01)
	check(panel.session.summary(1).contains("R 12"), panel.session.summary(1))

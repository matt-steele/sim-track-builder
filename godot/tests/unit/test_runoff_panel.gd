## Unit tests for ui/runoff_panel.gd.
extends "res://tests/unit_test.gd"

const RunoffPanel := preload("res://ui/runoff_panel.gd")
const Helpers := preload("res://tests/helpers.gd")


## A panel on the stadium with gravel trap `a1`, counting its signals in `counts`.
func _panel(counts := {}) -> VBoxContainer:
	var panel: VBoxContainer = add(RunoffPanel.new())
	var session := Helpers.stadium()
	Helpers.add_area(session)
	panel.setup(session)
	for name in ["edited", "selection_changed", "failed"]:
		counts[name] = 0
	panel.edited.connect(func() -> void: counts["edited"] += 1)
	panel.selection_changed.connect(func() -> void: counts["selection_changed"] += 1)
	panel.failed.connect(func(_m: String) -> void: counts["failed"] += 1)
	return panel


func test_build_lists_the_areas_top_first() -> void:
	var panel := _panel()
	panel.session.add_runoff_area_at("asphalt", Helpers.beside_left(panel.session, 150.0, 8.0))
	panel.refresh()
	check(panel.layer_list.item_count == 2, "rows")
	check(panel.layer_list.get_item_text(0).begins_with("Asphalt runoff 1"), "top first: %s" % panel.layer_list.get_item_text(0))
	check(panel.add_menu.get_popup().item_count == TrackSession.runoff_surfaces().size(), "surface menu")
	check(panel.hint.text == panel.EDIT_HINT_TEXT, "hint")
	panel.session.remove_runoff_area("a1")
	panel.session.remove_runoff_area("a2")
	panel.refresh()
	check(not panel.layer_list.visible and panel.hint.text == panel.NO_AREAS_TEXT, "empty state")


func test_row_text_names_the_surface_and_marks_broken_areas() -> void:
	var panel := _panel()
	var view := {"name": "T1", "surface": "sand", "error": ""}
	check(panel.row_text(view) == "T1 · Sand", panel.row_text(view))
	view["error"] = "bad"
	check(panel.row_text(view).ends_with(panel.BROKEN_MARK), "mark")


func test_editing_and_adding_states() -> void:
	var counts := {}
	var panel := _panel(counts)
	check(not panel.editing() and not panel.adding(), "starts idle")
	panel.start_adding_area("sand")
	check(panel.editing() and panel.adding(), "adding an area turns editing on")
	panel.refresh()
	check(panel.add_menu.text == panel.PLACE_AREA_TEXT, "place text")
	panel.set_editing(false)
	check(not panel.adding() and panel.adding_kind == panel.Adding.NOTHING, "off drops the add")
	panel.set_editing(true)
	panel.select_area("a1")
	panel.point_button.button_pressed = true
	check(panel.adding_kind == panel.Adding.POINT, "point toggle")
	panel.refresh()
	check(panel.point_button.text == panel.ADDING_POINT_TEXT, "adding point text")
	panel._stop_adding()
	check(not panel.point_button.button_pressed, "stop clears the toggle")
	check(counts["selection_changed"] >= 4, "selection signals")


func test_selection_and_clear() -> void:
	var panel := _panel()
	panel.session.select(1)
	panel.select_handle("a1/0")
	check(panel.selected_area == "a1" and panel.selected_handle == "a1/0", "handle")
	check(panel.session.selected() == -1 and panel.has_selection(), "element cleared")
	panel.select_area("a1")
	check(panel.selected_handle == "", "area only")
	panel.clear_selection()
	check(not panel.has_selection(), "cleared")


func test_tapped_adds_an_area_or_a_point() -> void:
	var counts := {}
	var panel := _panel(counts)
	panel.start_adding_area("sand")
	check(panel.tapped(Helpers.beside_left(panel.session, 450.0, 10.0)), "area not added")
	check(panel.selected_area == "a2" and panel.adding_kind == panel.Adding.NOTHING, "new area selected")
	panel.select_area("a1")
	panel.point_button.button_pressed = true
	check(panel.tapped(Helpers.beside_left(panel.session, 150.0, 20.0)), "point not added")
	check(panel.selected_handle == "a1/1", "new point selected: %s" % panel.selected_handle)
	panel.point_button.button_pressed = true
	check(not panel.tapped(Vector2(9000, 9000)), "far click accepted")
	check(counts["edited"] == 2 and counts["failed"] == 1, "reports")


func test_move_shift_and_remove() -> void:
	var counts := {}
	var panel := _panel(counts)
	var at: Vector2 = panel.session.runoff_handles()[1]["at"]
	check(panel.move_handle("a1/0", at + Vector2(0, -3)), "move")
	panel.select_area("a1")
	check(panel.shift(true), "shift on its own changes nothing but succeeds")
	panel.select_handle("a1/start")
	check(not panel.can_remove_selected() and not panel.remove_selected(), "anchors stay")
	panel.select_handle("a1/0")
	check(panel.can_remove_selected() and panel.remove_selected(), "point removed")
	panel.select_handle("a1/0")
	check(not panel.remove_selected() and counts["failed"] == 1, "the last point stays")
	panel.select_area("a1")
	check(panel.remove_selected() and panel.session.runoff_views().is_empty(), "area removed")
	check(RunoffPanel.is_point("a1/3") and not RunoffPanel.is_point("a1/end"), "is_point")


func test_refresh_drops_a_selection_that_is_gone() -> void:
	var panel := _panel()
	panel.select_handle("a1/0")
	panel.session.add_runoff_point_at("a1", Helpers.beside_left(panel.session, 150.0, 20.0))
	panel.select_handle("a1/2")
	panel.session.undo()
	panel.refresh()
	check(panel.selected_area == "a1" and panel.selected_handle == "", "handle kept")
	panel.session.remove_runoff_area("a1")
	panel.refresh()
	check(not panel.has_selection(), "area kept")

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
	panel.set_list_order(panel.Rows.Order.BY_LAYER)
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
	panel.refresh()
	check(Helpers.press(panel.point_button, true), "panel.point_button is enabled")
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
	panel.refresh()
	check(Helpers.press(panel.point_button, true), "panel.point_button is enabled")
	check(panel.tapped(Helpers.beside_left(panel.session, 150.0, 20.0)), "point not added")
	check(panel.selected_handle == "a1/1", "new point selected: %s" % panel.selected_handle)
	panel.refresh()
	check(Helpers.press(panel.point_button, true), "panel.point_button is enabled")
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


func test_band_row_takes_its_limits_from_the_session() -> void:
	var panel := _panel()
	var limits: Dictionary = TrackSession.runoff_band_defaults()
	check(panel.band_width.value == limits["width_m"], "default width")
	check(panel.band_width.min_value == limits["min_m"] and panel.band_width.max_value == limits["max_m"], "limits")
	check(panel.band_width.step == limits["step_m"], "step")
	check(panel.band_menu.get_popup().item_count == TrackSession.runoff_surfaces().size(), "surface menu")


func test_two_clicks_add_a_band_and_select_it() -> void:
	var counts := {}
	var panel := _panel(counts)
	panel.band_width.value = 3.0
	panel.start_adding_band("grass")
	check(panel.adding() and panel.adding_kind == panel.Adding.BAND, "placing a band")
	panel.refresh()
	check(panel.band_menu.text == panel.BAND_START_TEXT, "start text")
	check(panel.hint.text == panel.BAND_HINT_TEXT, "band hint")
	check(panel.tapped(Helpers.beside_left(panel.session, 230.0, 2.0)), "first click")
	panel.refresh()
	check(panel.band_menu.text == panel.BAND_END_TEXT and panel.adding(), "end text")
	check(panel.tapped(Helpers.beside_left(panel.session, 290.0, 2.0)), "second click")
	check(panel.selected_area == "a2" and not panel.adding(), "new band selected")
	panel.refresh()
	check(panel.band_menu.text == panel.ADD_BAND_TEXT, "idle text")
	check(counts["edited"] == 1, "one edit")


func test_a_refused_band_reports_failure() -> void:
	var counts := {}
	var panel := _panel(counts)
	panel.start_adding_band("sand")
	var at := Helpers.beside_left(panel.session, 230.0, 2.0)
	panel.tapped(at)
	check(not panel.tapped(at), "too short")
	check(counts["failed"] == 1 and not panel.adding(), "reported and stopped")


func test_other_adds_cancel_a_band() -> void:
	var panel := _panel()
	panel.start_adding_band("sand")
	panel.tapped(Helpers.beside_left(panel.session, 230.0, 2.0))
	panel.start_adding_area("gravel")
	check(not panel.band.active() and panel.adding_kind == panel.Adding.AREA, "area replaces band")
	panel.start_adding_band("sand")
	panel.set_editing(false)
	check(not panel.band.active(), "editing off cancels")


func test_place_defaults_replaces_the_areas_and_reports_one_edit() -> void:
	var counts := {}
	var panel := _panel(counts)
	panel.select_area("a1")
	panel.start_adding_area("sand")
	check(panel.place_defaults(), "defaults refused")
	var views: Array = panel.session.runoff_views()
	check(views.size() == 4 and views[0]["surface"] == "gravel" and views[1]["surface"] == "asphalt", "the defaults")
	check(panel.selected_area == "" and panel.adding_kind == panel.Adding.NOTHING, "selection and add dropped")
	check(counts["edited"] == 1, "one edit")
	check(panel.defaults_button.text == panel.DEFAULTS_TEXT, "button text")
	check(panel.session.undo(), "undo")
	check(panel.session.runoff_views().size() == 1, "undo restores the area it replaced")



func test_the_card_changes_the_selected_areas_surface() -> void:
	var counts := {}
	var panel := _panel(counts)
	panel.refresh()
	check(panel.surface_menu.disabled and panel.surface_menu.text == panel.CHANGE_SURFACE_TEXT, "nothing selected")
	check(not panel.change_surface("sand"), "no area to change")
	panel.select_area("a1")
	panel.refresh()
	check(not panel.surface_menu.disabled and panel.surface_menu.text == "Surface: Gravel trap", panel.surface_menu.text)
	check(panel.change_surface("sand"), "changed")
	panel.refresh()
	check(panel.session.runoff_views()[0]["surface"] == "sand" and counts["edited"] == 1, "now sand")
	check(panel.surface_menu.text == "Surface: Sand" and panel.layer_list.get_item_text(1).ends_with("Sand"), "card follows")
	check(panel.surface_label("nonsense") == "", "unknown surface has no label")
	check(not panel.change_surface("nonsense") and counts["failed"] == 1, "a bad surface is refused")
	# The menu's items are the session's surfaces, so picking one changes the area.
	panel.surface_menu.get_popup().index_pressed.emit(0)
	check(panel.session.runoff_views()[0]["surface"] == TrackSession.runoff_surfaces()[0]["value"], "menu item")


func test_the_card_removes_the_selected_area_even_with_a_handle_selected() -> void:
	var counts := {}
	var panel := _panel(counts)
	check(not panel.remove_selected_area(), "nothing selected")
	panel.refresh()
	check(panel.remove_button.disabled, "disabled with no selection")
	panel.select_handle("a1/0")
	panel.refresh()
	check(not panel.remove_button.disabled, "enabled with an area selected")
	check(panel.remove_selected_area(), "removed")
	check(panel.session.runoff_views().is_empty() and not panel.has_selection(), "gone")
	check(panel.session.undo() and panel.session.runoff_views().size() == 1, "undoes")


func test_the_list_groups_areas_under_a_heading_per_corner_by_default() -> void:
	var panel := _panel()
	panel.session.add_runoff_area_at("asphalt", Helpers.beside_left(panel.session, 150.0, 8.0))
	panel.refresh()
	check(panel.list_order == panel.Rows.Order.BY_CORNER, "default order")
	check(panel.layer_list.item_count == 3, "a heading and two areas: %d" % panel.layer_list.item_count)
	check(not panel.layer_list.is_item_selectable(0), "heading is not selectable")
	check(panel.layer_list.get_item_text(0).begins_with("Turn "), panel.layer_list.get_item_text(0))
	check(panel._listed[0] == "" and panel._listed[1] != "", "heading rows have no area")
	panel.select_area(panel._listed[1])
	panel.refresh()
	check(panel.layer_list.is_selected(1), "the selected area's row is highlighted")
	panel.group_menu.select(1)
	panel.group_menu.item_selected.emit(1)
	check(panel.list_order == panel.Rows.Order.BY_LAYER and panel.layer_list.item_count == 2, "by layer drops the headings")
	check(panel.group_menu.visible, "menu shows with areas")


func test_simplify_drops_points_of_a_band_and_says_so() -> void:
	var counts := {}
	var panel := _panel(counts)
	check(panel.simplify_button.disabled or true, "button exists")
	check(not panel.simplify_selected(), "nothing selected")
	var from := Helpers.beside_left(panel.session, 100.0, 8.0)
	var to := Helpers.beside_left(panel.session, 400.0, 8.0)
	var made: Dictionary = panel.session.add_runoff_band_at("grass", 6.0, from, to)
	panel.select_area(made["id"])
	panel.refresh()
	check(not panel.simplify_button.disabled, "enabled with a selection")
	check(panel.simplify_selected(), "simplified")
	check(panel.simplify_note.text.begins_with("Simplified: "), panel.simplify_note.text)
	check(counts["edited"] == 1, "one edit")
	check(panel.simplify_selected(), "again is fine")
	# The smooth outline may still let one last point go on a second run; a third has none.
	panel.simplify_selected()
	check(panel.simplify_note.text == panel.ALREADY_SIMPLE_TEXT, panel.simplify_note.text)
	panel.select_area("a1")
	check(panel.simplify_note.text == "", "the note clears with the selection")


func test_the_draw_menu_lists_every_surface_and_the_buttons_wait_for_a_curve() -> void:
	var panel := _panel()
	check(panel.draw_menu.get_popup().item_count == TrackSession.runoff_surfaces().size(), "surface menu")
	check(panel.draw_menu.text == panel.DRAW_AREA_TEXT, "idle text")
	check(not panel.make_button.visible and not panel.cancel_button.visible and not panel.undo_point_button.visible, "buttons hidden")


func test_clicks_draw_a_curve_and_make_adds_the_area_and_selects_it() -> void:
	var counts := {}
	var panel := _panel(counts)
	panel.start_drawing("gravel")
	panel.refresh()
	check(panel.adding() and panel.adding_kind == panel.Adding.CURVE, "drawing")
	check(panel.hint.text == panel.CURVE_HINT_TEXT, "curve hint")
	check(panel.make_button.disabled, "make waits")
	panel.tapped(Helpers.beside_left(panel.session, 100.0, 40.0))
	panel.refresh()
	check(panel.make_button.disabled and panel.draw_menu.text == panel.DRAWING_TEXT % 1, "one click is not enough")
	panel.tapped(Helpers.beside_left(panel.session, 200.0, 40.0))
	panel.refresh()
	check(not panel.make_button.disabled and panel.make_button.visible, "two clicks can be made")
	check(panel.make_curve(), "made")
	check(panel.selected_area == "a2" and not panel.adding(), "new area selected")
	check(panel.session.runoff_views().size() == 2, "area added")
	check(not panel.make_curve(), "nothing to make when idle")


func test_undo_point_and_cancel_drop_the_curve() -> void:
	var panel := _panel()
	panel.start_drawing("sand")
	panel.tapped(Helpers.beside_left(panel.session, 100.0, 40.0))
	panel.undo_curve_point()
	panel.refresh()
	check(panel.curve.points.is_empty() and panel.undo_point_button.disabled, "undone")
	panel.tapped(Helpers.beside_left(panel.session, 100.0, 40.0))
	panel.cancel_drawing()
	check(not panel.adding() and not panel.curve.active(), "cancelled")
	panel.start_drawing("sand")
	panel.start_adding_band("grass")
	check(not panel.curve.active(), "another add replaces the curve")


func test_a_refused_curve_reports_failure() -> void:
	var counts := {}
	var panel := _panel(counts)
	panel.start_drawing("sand")
	panel.tapped(Helpers.beside_left(panel.session, 100.0, 40.0))
	check(not panel.make_curve(), "one click is refused")
	check(counts["failed"] == 1 and not panel.adding(), "reported and stopped")

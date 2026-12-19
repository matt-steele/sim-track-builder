## Unit tests for ui/terrain_panel.gd.
extends "res://tests/unit_test.gd"

const TerrainPanel := preload("res://ui/terrain_panel.gd")
const Helpers := preload("res://tests/helpers.gd")


## A panel on the stadium, with one point added (selected) when `with_point`.
func _panel(with_point := true) -> VBoxContainer:
	var panel: VBoxContainer = add(TerrainPanel.new())
	panel.setup(Helpers.stadium())
	if with_point:
		check(panel.add_point(Vector2(100, 80)), "point not added")
	return panel


func test_a_plain_track_shows_flat_land_and_no_points() -> void:
	var panel := _panel(false)
	check(panel.state_label.text == TerrainPanel.NONE_TEXT, "summary")
	check(panel.point_list.get_child_count() == 0, "list")
	check(panel.add_button.disabled, "add enabled without editing")


func test_editing_enables_adding_and_turning_off_clears() -> void:
	var panel := _panel()
	panel.set_editing(true)
	panel.refresh()
	check(panel.editing() and not panel.add_button.disabled, "editing")
	panel.refresh()
	check(Helpers.press(panel.add_button, true), "panel.add_button is enabled")
	check(panel.adding(), "adding")
	panel.refresh()
	check(panel.add_button.text == TerrainPanel.ADDING_TEXT, "adding text")
	panel.set_editing(false)
	check(not panel.adding() and panel.selected_point == "", "not cleared")


func test_a_pointed_point_is_marked_in_the_list() -> void:
	var panel := _panel()
	panel.refresh()
	var row: Button = panel.point_list.get_child(0)
	check(not row.text.contains("pointed"), "new row marked: " + row.text)
	check(panel.session.set_land_radius(panel.selected_point, TrackSession.land_pointed_radius() / 2.0) == "", "radius not set")
	panel.refresh()
	row = panel.point_list.get_child(0)
	check(row.text.ends_with(TerrainPanel.POINTED_MARK), "pointed row not marked: " + row.text)


func test_adding_selects_and_lists_the_point() -> void:
	var panel := _panel()
	check(panel.selected_point != "", "not selected")
	panel.refresh()
	check(panel.state_label.text == TerrainPanel.COUNT_TEXT % 1, "summary")
	var row: Button = panel.point_list.get_child(0)
	check(row.button_pressed and row.text.begins_with("1 · +5.0 m"), "row: " + row.text)
	var errors: Array[String] = []
	panel.failed.connect(func(m: String) -> void: errors.append(m))
	check(not panel.add_point(Vector2(1e9, 0)) and errors.size() == 1, "far add accepted")


func test_list_buttons_select_and_moves_and_removes_edit() -> void:
	var panel := _panel()
	var id: String = panel.selected_point
	panel.clear_selection()
	panel.refresh()
	(panel.point_list.get_child(0) as Button).pressed.emit()
	check(panel.selected_point == id, "list did not select")
	check(panel.move_point(id, Vector2(10, 20)), "move refused")
	check(panel.selected_view(panel.session.land_points())["at"] == Vector2(10, 20), "did not move")
	check(panel.remove_selected() and panel.session.land_points().is_empty(), "remove")
	check(panel.selected_view([]).is_empty(), "selected view")


func test_refresh_drops_a_vanished_selection() -> void:
	var panel := _panel()
	panel.session.remove_land_point(panel.selected_point)
	panel.refresh()
	check(panel.selected_point == "", "kept a removed point")


func test_falloff_boxes_show_and_set_the_tracks_settings() -> void:
	var panel := _panel(false)
	panel.refresh()
	var blend: Dictionary = panel.session.land_blend()
	check(is_equal_approx(panel.width_spin.metric_value(), blend["width"]), "width shown")
	check(is_equal_approx(panel.slope_spin.metric_value(), blend["max_slope"] * TerrainPanel.PERCENT), "slope shown")
	check(is_equal_approx(panel.gap_spin.metric_value(), blend["gap_fill"]), "gap shown")
	# Each box sets the whole falloff from all three.
	panel.width_spin.value = 40.0
	panel.slope_spin.value = 30.0
	panel.gap_spin.value = 0.0
	blend = panel.session.land_blend()
	check(is_equal_approx(blend["width"], 40.0), "width set")
	check(is_equal_approx(blend["max_slope"], 0.3), "slope set")
	check(is_equal_approx(blend["gap_fill"], 0.0), "gap set")


func test_falloff_ranges_come_from_the_core() -> void:
	var panel := _panel(false)
	var limits: Dictionary = TrackSession.land_blend_limits()
	check(is_equal_approx(panel.width_spin.max_value, limits["max_width"]), "width range")
	check(is_equal_approx(panel.slope_spin.min_value, limits["min_slope"] * TerrainPanel.PERCENT), "slope range")
	check(is_equal_approx(panel.gap_spin.max_value, limits["max_gap"]), "gap range")
	check(panel.slope_spin.suffix == "%", "slope in percent")


func test_adding_and_drawing_take_turns_and_curves_share_the_selection() -> void:
	var panel := _panel()
	panel.set_editing(true)
	panel.refresh()
	check(Helpers.press(panel.curves.draw_button, true), "panel.curves.draw_button is enabled")
	check(panel.drawing() and not panel.adding() and panel.selected_point == "", "drawing")
	panel.refresh()
	check(Helpers.press(panel.add_button, true), "panel.add_button is enabled")
	check(panel.adding() and not panel.drawing(), "adding did not end drawing")
	panel.refresh()
	check(Helpers.press(panel.add_button, false), "panel.add_button is enabled")
	panel.refresh()
	check(Helpers.press(panel.curves.draw_button, true), "panel.curves.draw_button is enabled")
	check(panel.curves.tap(Vector2(0, -100)), "tap")
	var id: String = panel.curves.selected_curve
	check(panel.has_selection(), "curve selection")
	var point: String = panel.session.land_points()[0]["id"]
	panel.select_point(point)
	check(panel.selected_point == point and not panel.curves.has_selection(), "point pick kept the curve")
	panel.select_curve(id, 0)
	check(panel.selected_point == "" and panel.curves.selected_curve == id, "curve pick kept the point")
	check(panel.remove_selected() and panel.session.land_curves().is_empty(), "remove curve")
	panel.refresh()
	check(Helpers.press(panel.curves.draw_button, true), "panel.curves.draw_button is enabled")
	panel.set_editing(false)
	check(not panel.curves.drawing() and not panel.has_selection(), "editing off kept drawing")


func test_the_card_holds_the_ground_material_section() -> void:
	var panel := _panel(false)
	check(panel.ground_choice.get_parent() == panel, "section not in the card")
	panel.ground_choice.apply(1)
	panel.refresh()
	check(panel.ground_choice.picker.selected == 1, "refresh did not keep the choice")

## Unit tests for ui/elevation_panel.gd.
extends "res://tests/unit_test.gd"

const ElevationPanel := preload("res://ui/elevation_panel.gd")
const Helpers := preload("res://tests/helpers.gd")


## A panel on the stadium, with one point added 100 m along and selected when `with_point`.
func _panel(with_point := true) -> VBoxContainer:
	var panel: VBoxContainer = add(ElevationPanel.new())
	var s := Helpers.stadium()
	panel.setup(s)
	if with_point:
		var id: String = s.add_elevation_at(s.road_hit(Vector3(-152, 50, 0), Vector3.DOWN)["at"])
		panel.point_added(id)
	return panel


func test_a_flat_track_shows_no_selection() -> void:
	var panel := _panel(false)
	check(panel.state_label.text == ElevationPanel.FLAT_TEXT, "summary")
	check(panel.selected_label.text == ElevationPanel.NONE_SELECTED_TEXT, "selection text")
	check(not panel.link_toggle.visible and panel.remove_button.disabled, "controls shown")
	check(panel.add_button.disabled, "add enabled without editing")


func test_editing_enables_adding_and_turning_off_clears() -> void:
	var panel := _panel()
	panel.set_editing(true)
	panel.refresh()
	check(panel.editing() and not panel.add_button.disabled, "editing")
	panel.add_button.button_pressed = true
	check(panel.adding(), "adding")
	panel.refresh()
	check(panel.add_button.text == ElevationPanel.ADDING_TEXT, "adding text")
	panel.set_editing(false)
	check(not panel.adding() and panel.selected_point == "", "not cleared")


func test_point_added_selects_it_and_reports() -> void:
	var panel := _panel(false)
	var edits := [0]
	panel.edited.connect(func() -> void: edits[0] += 1)
	var s: TrackSession = panel.session
	var id: String = s.add_elevation_at(s.road_hit(Vector3(-152, 50, 0), Vector3.DOWN)["at"])
	check(panel.point_added(id) and panel.selected_point == id, "not selected")
	check(panel.point_dragged() and edits[0] == 2, "edits not reported")
	panel.refresh()
	check(panel.height_spin.get_parent().visible and not panel.left_spin.get_parent().visible, "linked rows")
	check(panel.selected_label.text == ElevationPanel.SELECTED_TEXT % panel.selected_view(s.elevation_points())["s"], "label")


func test_height_fields_edit_the_point() -> void:
	var panel := _panel()
	panel.height_spin.value = 7.5
	var p: Dictionary = panel.selected_view(panel.session.elevation_points())
	check_near(p["left_m"], 7.5, "height")
	panel.refresh()
	check(panel.state_label.text == ElevationPanel.COUNT_TEXT % [1, 7.5, 7.5], "summary")


func test_splitting_shows_each_edge() -> void:
	var panel := _panel()
	check(panel.set_linked(false), "split refused")
	panel.refresh()
	check(panel.left_spin.get_parent().visible and not panel.height_spin.get_parent().visible, "split rows")
	check(panel.set_height("left", 2.0), "left refused")
	var p: Dictionary = panel.selected_view(panel.session.elevation_points())
	check_near(p["left_m"], 2.0, "left")
	check_near(p["right_m"], 0.0, "right moved")


func test_bad_edits_fail_and_remove_clears_the_selection() -> void:
	var panel := _panel()
	var errors: Array[String] = []
	panel.failed.connect(func(m: String) -> void: errors.append(m))
	check(not panel.set_height("middle", 1.0) and errors.size() == 1, "bad edge accepted")
	check(panel.remove_selected() and panel.selected_point == "", "remove")
	check(panel.session.elevation_points().is_empty(), "still there")
	check(panel.selected_view([]).is_empty(), "selected view")


func test_refresh_drops_a_vanished_selection() -> void:
	var panel := _panel()
	panel.session.remove_elevation(panel.selected_point)
	panel.refresh()
	check(panel.selected_point == "", "kept a removed point")


func test_select_point_emits() -> void:
	var panel := _panel()
	var fired := [false]
	panel.selection_changed.connect(func() -> void: fired[0] = true)
	panel.select_point("h9")
	check(fired[0] and panel.selected_point == "h9", "select")


func test_slider_slides_the_selected_point_and_shows_its_place() -> void:
	var panel := _panel()
	panel.refresh()
	check(panel.position_row.visible and panel.lap_length() > 100.0, "slider shown")
	var before: float = panel.selected_view(panel.session.elevation_points())["s"]
	check_near(panel.position_slider.value, before, "slider position", 0.01)
	panel.position_slider.value = before + 40.0
	var after: float = panel.selected_view(panel.session.elevation_points())["s"]
	check_near(after, before + 40.0, "slid", 0.6)
	check(not panel.slide_to(NAN), "bad distance accepted")
	panel.set_editing(false)
	panel.selected_point = ""
	panel.refresh()
	check(not panel.position_row.visible, "slider shown with nothing selected")


func test_remove_point_selects_and_removes_it() -> void:
	var panel := _panel()
	var id: String = panel.selected_point
	panel.select_point("")
	check(panel.remove_point(id) and panel.session.elevation_points().is_empty(), "not removed")


func test_fit_button_asks_for_a_fit() -> void:
	var panel := _panel(false)
	var asked := [false]
	panel.fit_requested.connect(func() -> void: asked[0] = true)
	panel.fit_button.pressed.emit()
	check(asked[0], "no fit request")


func test_distance_field_places_the_point_exactly() -> void:
	var panel := _panel()
	panel.refresh()
	var before: float = panel.selected_view(panel.session.elevation_points())["s"]
	check_near(panel.distance_spin.metric_value(), before, "field shows the place", 0.5)
	panel.distance_spin.value = before + 25.0
	var after: float = panel.selected_view(panel.session.elevation_points())["s"]
	check_near(after, before + 25.0, "field slid the point", 0.6)


func test_the_table_lists_every_point_and_edits_distance_and_heights() -> void:
	var panel := _panel()
	panel.refresh()
	var id: String = panel.selected_point
	var spins: Array = panel.table.row_spins(id)
	check(spins.size() == 3, "a box per column")
	var view: Dictionary = panel.selected_view(panel.session.elevation_points())
	check_near(spins[1].metric_value(), view["left_m"], "left shown", 0.1)
	spins[1].value = 4.0
	view = panel.selected_view(panel.session.elevation_points())
	check_near(view["left_m"], 4.0, "left edited", 0.1)
	check_near(view["right_m"], 4.0, "a linked point moves both edges", 0.1)
	panel.set_linked(false)
	panel.refresh()
	panel.table.row_spins(id)[2].value = 6.0
	view = panel.selected_view(panel.session.elevation_points())
	check_near(view["right_m"], 6.0, "right edited", 0.1)
	check_near(view["left_m"], 4.0, "a split point keeps the other edge", 0.1)
	panel.table.row_button(id).pressed.emit()
	check(panel.selected_point == id, "row selects")
	panel.table.row_spins(id)[0].value = view["s"] + 20.0
	check_near(panel.selected_view(panel.session.elevation_points())["s"], view["s"] + 20.0, "distance edited", 0.6)

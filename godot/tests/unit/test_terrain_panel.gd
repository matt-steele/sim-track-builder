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
	panel.add_button.button_pressed = true
	check(panel.adding(), "adding")
	panel.refresh()
	check(panel.add_button.text == TerrainPanel.ADDING_TEXT, "adding text")
	panel.set_editing(false)
	check(not panel.adding() and panel.selected_point == "", "not cleared")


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

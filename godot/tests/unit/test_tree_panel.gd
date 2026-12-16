## Unit tests for ui/tree_panel.gd.
extends "res://tests/unit_test.gd"

const TreePanel := preload("res://ui/tree_panel.gd")
const Helpers := preload("res://tests/helpers.gd")


## A panel on the stadium, adding on, with one band added (selected) when `with_band`.
func _panel(with_band := true) -> VBoxContainer:
	var panel: VBoxContainer = add(TreePanel.new())
	panel.setup(Helpers.stadium())
	panel.set_editing(true)
	panel.add_button.button_pressed = true
	if with_band:
		var centre: PackedVector2Array = panel.session.edge(0)
		check(panel.tapped(centre[2]), "first tap refused")
		check(panel.tapped(centre[10]), "band not added")
	return panel


func test_a_plain_track_shows_no_bands() -> void:
	var panel := _panel(false)
	check(panel.state_label.text == TreePanel.NONE_TEXT, "summary")
	check(panel.band_list.get_child_count() == 0, "list")


func test_adding_takes_two_clicks_and_says_which() -> void:
	var panel := _panel(false)
	panel.refresh()
	check(panel.adding() and panel.add_button.text == TreePanel.FIRST_TEXT, "first prompt")
	check(panel.tapped(Vector2(1, 1)) and panel.has_first_point, "first click")
	panel.refresh()
	check(panel.add_button.text == TreePanel.SECOND_TEXT, "second prompt")
	# Toggling add off forgets the half-placed band.
	panel.add_button.button_pressed = false
	check(not panel.has_first_point, "first point kept")
	panel.refresh()
	check(panel.add_button.text == TreePanel.ADD_TEXT, "idle text")


func test_adding_selects_lists_and_ends_adding() -> void:
	var panel := _panel()
	check(panel.selected_band != "" and not panel.adding(), "not selected or still adding")
	panel.refresh()
	check(panel.state_label.text == TreePanel.COUNT_TEXT % 1, "summary")
	var row: Button = panel.band_list.get_child(0)
	check(row.button_pressed and row.text.begins_with("1 · "), "row: " + row.text)


func test_a_refused_band_reports_why() -> void:
	var panel := _panel(false)
	var errors: Array[String] = []
	panel.failed.connect(func(m: String) -> void: errors.append(m))
	panel.tapped(Vector2(1, 1))
	check(not panel.tapped(Vector2(1, 1)) and errors.size() == 1, "a zero-length band was accepted")


func test_list_moves_and_removes_edit() -> void:
	var panel := _panel()
	var id: String = panel.selected_band
	panel.clear_selection()
	panel.refresh()
	(panel.band_list.get_child(0) as Button).pressed.emit()
	check(panel.selected_band == id, "list did not select")
	var before: float = panel.selected_view(panel.session.tree_bands())["length"]
	check(panel.move_handle(id + "/end", panel.session.edge(0)[20]), "move refused")
	check(panel.selected_view(panel.session.tree_bands())["length"] > before, "end did not move")
	check(panel.remove_selected() and panel.session.tree_bands().is_empty(), "remove")
	check(panel.selected_view([]).is_empty(), "selected view")


func test_turning_editing_off_clears_and_rows_name_broken_bands() -> void:
	var panel := _panel()
	panel.set_editing(false)
	check(panel.selected_band == "" and not panel.adding(), "not cleared")
	var broken := {"number": 2, "error": "gone", "side": "left", "length": 0.0}
	check(TreePanel.row_text(broken) == TreePanel.BROKEN_ROW_TEXT % 2, "broken row")

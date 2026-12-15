## Unit tests for ui/sector_panel.gd.
extends "res://tests/unit_test.gd"

const SectorPanel := preload("res://ui/sector_panel.gd")
const Helpers := preload("res://tests/helpers.gd")


## A panel on the stadium, with one sector line added (selected) when `with_line`.
func _panel(with_line := true) -> VBoxContainer:
	var panel: VBoxContainer = add(SectorPanel.new())
	panel.setup(Helpers.stadium())
	if with_line:
		check(panel.add_line(panel.session.edge(TrackSession.EDGE_CENTRE)[10]), "line not added")
		panel.refresh()
	return panel


func test_a_new_track_is_timed_automatically() -> void:
	var panel := _panel(false)
	check(panel.state_label.text == SectorPanel.AUTOMATIC_TEXT, "summary: " + panel.state_label.text)
	check(panel.line_list.get_child_count() == 0, "list")
	check(panel.add_button.disabled and panel.automatic_button.disabled, "buttons")
	check(panel.remove_button.disabled, "remove with nothing selected")
	check(panel.hint.text.contains("2 sector lines") and panel.hint.text.contains("20 m"), "hint: " + panel.hint.text)


func test_summary_words() -> void:
	check(SectorPanel.summary(true, 0, 2) == SectorPanel.AUTOMATIC_TEXT, "automatic")
	check(SectorPanel.summary(false, 0, 2) == SectorPanel.ONE_SECTOR_TEXT, "one sector")
	check(SectorPanel.summary(false, 1, 2) == SectorPanel.COUNT_TEXT % [1, 2], "count")


func test_editing_enables_adding_and_turning_off_clears() -> void:
	var panel := _panel()
	panel.set_editing(true)
	panel.refresh()
	check(panel.editing() and not panel.add_button.disabled, "editing")
	panel.add_button.button_pressed = true
	check(panel.adding(), "adding")
	panel.refresh()
	check(panel.add_button.text == SectorPanel.ADDING_TEXT, "adding text")
	panel.set_editing(false)
	check(not panel.adding() and panel.selected_line == "", "not cleared")


func test_adding_selects_lists_and_stops_at_the_limit() -> void:
	var panel := _panel()
	check(panel.selected_line != "", "not selected")
	check(panel.state_label.text == SectorPanel.COUNT_TEXT % [1, 2], "summary: " + panel.state_label.text)
	var row: Button = panel.line_list.get_child(0)
	check(row.button_pressed and row.text.begins_with("Sector line 1 ·"), "row: " + row.text)
	check(not panel.remove_button.disabled and not panel.automatic_button.disabled, "buttons")
	panel.set_editing(true)
	check(panel.add_line(panel.session.edge(TrackSession.EDGE_CENTRE)[40]), "second refused")
	panel.refresh()
	check(panel.add_button.disabled, "add enabled past the limit")
	var errors: Array[String] = []
	panel.failed.connect(func(m: String) -> void: errors.append(m))
	check(not panel.add_line(panel.session.edge(TrackSession.EDGE_CENTRE)[70]) and errors.size() == 1, "third added")


func test_list_buttons_select_and_drags_and_removes_edit() -> void:
	var panel := _panel()
	var id: String = panel.selected_line
	panel.clear_selection()
	panel.refresh()
	(panel.line_list.get_child(0) as Button).pressed.emit()
	check(panel.selected_line == id, "list did not select")
	var before: float = panel.session.sector_lines()[0]["s"]
	check(panel.move_line(id, panel.session.edge(TrackSession.EDGE_CENTRE)[20]), "drag refused")
	check(panel.session.sector_lines()[0]["s"] > before, "line did not move")
	check(not panel.move_line("s99", Vector2.ZERO), "unknown line dragged")
	check(panel.remove_selected() and panel.session.sector_lines().is_empty(), "remove")
	panel.refresh()
	check(panel.state_label.text == SectorPanel.ONE_SECTOR_TEXT, "one sector after removing")


func test_automatic_drops_every_line() -> void:
	var panel := _panel()
	check(panel.use_automatic() and panel.session.sectors_automatic(), "not automatic")
	panel.refresh()
	check(panel.selected_line == "" and panel.automatic_button.disabled, "state")


func test_refresh_drops_a_vanished_selection() -> void:
	var panel := _panel()
	panel.session.remove_sector_line(panel.selected_line)
	panel.refresh()
	check(panel.selected_line == "", "kept a removed line")

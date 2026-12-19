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
	panel.refresh()
	check(Helpers.press(panel.add_button, true), "panel.add_button is enabled")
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


func test_the_card_opens_with_add_automatic_sectors_ready() -> void:
	var panel := _panel(false)
	check(panel.add_automatic_button.visible and panel.add_automatic_button.text == SectorPanel.ADD_AUTOMATIC_TEXT, "button text")
	panel.set_editing(true)
	panel.refresh()
	check(not panel.add_automatic_button.disabled, "not ready once editing")
	check(panel.add_automatic(), "refused")
	panel.refresh()
	check(panel.session.sector_lines().size() == 2, "two lines expected")
	check(panel.state_label.text == SectorPanel.COUNT_TEXT % [2, 2], "summary: " + panel.state_label.text)


func test_rows_count_from_the_start_finish_then_from_the_timing_line() -> void:
	var panel := _panel()
	var row: Button = panel.line_list.get_child(0)
	check(row.text.contains("from the start/finish"), "row: " + row.text)
	check(panel.place_timing_line(panel.session.edge(TrackSession.EDGE_CENTRE)[5]), "timing line refused")
	panel.refresh()
	row = panel.line_list.get_child(0)
	check(row.text.contains("from the timing line"), "row: " + row.text)


func test_rows_never_widen_the_card() -> void:
	# L-14: a long row would widen the card, re-wrap the labels and move the buttons.
	var panel := _panel()
	var row: Button = panel.line_list.get_child(0)
	check(row.clip_text and row.tooltip_text == row.text, "row not clipped: " + row.text)
	check(row.text_overrun_behavior == TextServer.OVERRUN_TRIM_ELLIPSIS, "no ellipsis")


func test_the_start_finish_is_placed_by_a_click_and_goes_back_to_automatic() -> void:
	var panel := _panel(false)
	check(panel.start_label.text == SectorPanel.START_AUTOMATIC_TEXT, "start label: " + panel.start_label.text)
	check(panel.automatic_start_button.disabled and panel.place_start_button.disabled, "buttons before editing")
	panel.set_editing(true)
	panel.refresh()
	check(Helpers.press(panel.place_start_button, true), "panel.place_start_button is enabled")
	panel.refresh()
	check(panel.placing_start() and panel.place_start_button.text == SectorPanel.PLACING_START_TEXT, "placing")
	# The stadium's start straight is element 2; its middle is a good click.
	var middle: Vector2 = panel.session.edge(TrackSession.EDGE_CENTRE)[panel.session.edge(TrackSession.EDGE_CENTRE).size() - 5]
	var errors: Array[String] = []
	panel.failed.connect(func(m: String) -> void: errors.append(m))
	var placed: bool = panel.place_start(middle)
	check(placed or errors.size() == 1, "neither placed nor reported")
	check(not panel.placing_start(), "still placing")
	panel.session.set_start_element(2)
	panel.refresh()
	check(panel.start_label.text == SectorPanel.START_CHOSEN_TEXT % 3, "chosen label: " + panel.start_label.text)
	check(panel.use_automatic_start() and panel.session.start_element() == -1, "not automatic")


func test_the_separate_timing_line_is_added_moved_and_removed() -> void:
	var panel := _panel(false)
	check(panel.timing_label.text == SectorPanel.TIMING_SAME_TEXT and panel.same_line_button.disabled, "one line to begin with")
	var edge: Array = panel.session.edge(TrackSession.EDGE_CENTRE)
	check(panel.place_timing_line(edge[30]), "place refused")
	panel.set_editing(true)
	panel.refresh()
	check(panel.timing_label.text.begins_with("Separate:"), "label: " + panel.timing_label.text)
	check(panel.place_timing_button.text == SectorPanel.MOVE_TIMING_TEXT and not panel.same_line_button.disabled, "buttons")
	check(panel.move_timing_line(edge[60]), "drag refused")
	check(panel.use_start_line_for_timing() and panel.session.timing_line_view().is_empty(), "not removed")
	panel.refresh()
	check(panel.timing_label.text == SectorPanel.TIMING_SAME_TEXT, "label after removing")


func test_only_one_placing_mode_is_on_at_a_time() -> void:
	var panel := _panel(false)
	panel.set_editing(true)
	panel.refresh()
	check(Helpers.press(panel.add_button, true), "panel.add_button is enabled")
	panel.refresh()
	check(Helpers.press(panel.place_timing_button, true), "panel.place_timing_button is enabled")
	check(panel.placing_timing() and not panel.adding(), "timing should have replaced adding")
	panel.refresh()
	check(Helpers.press(panel.place_start_button, true), "panel.place_start_button is enabled")
	check(panel.placing_start() and not panel.placing_timing(), "start should have replaced timing")
	panel.set_editing(false)
	check(not panel.placing_start() and not panel.placing_timing(), "not cleared")

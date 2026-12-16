## Unit tests for ui/kerb_panel.gd.
extends "res://tests/unit_test.gd"

const KerbPanel := preload("res://ui/kerb_panel.gd")
const Helpers := preload("res://tests/helpers.gd")


## A panel on the stadium, with one kerb added (selected) on the left edge when `with_kerb`.
func _panel(with_kerb := true) -> VBoxContainer:
	var panel: VBoxContainer = add(KerbPanel.new())
	panel.setup(Helpers.stadium())
	if with_kerb:
		check(panel.add_kerb(panel.session.edge(TrackSession.EDGE_LEFT)[10]), "kerb not added")
	return panel


func test_a_plain_track_shows_no_kerbs() -> void:
	var panel := _panel(false)
	check(panel.state_label.text == KerbPanel.NONE_TEXT, "summary")
	check(panel.kerb_list.get_child_count() == 0, "list")
	check(panel.add_button.disabled, "add enabled without editing")


func test_defaults_replace_every_kerb_and_clear_the_selection() -> void:
	var panel := _panel()
	check(panel.place_defaults(), "defaults refused")
	panel.refresh()
	check(panel.selected_kerb == "", "selection kept")
	# The stadium's two hairpins: an apex and an exit kerb each.
	check(panel.state_label.text == KerbPanel.COUNT_TEXT % 4, "summary: " + panel.state_label.text)
	check(panel.kerb_list.get_child_count() == 4, "list")


func test_editing_enables_adding_and_turning_off_clears() -> void:
	var panel := _panel()
	panel.set_editing(true)
	panel.refresh()
	check(panel.editing() and not panel.add_button.disabled, "editing")
	panel.add_button.button_pressed = true
	check(panel.adding(), "adding")
	panel.refresh()
	check(panel.add_button.text == KerbPanel.ADDING_TEXT, "adding text")
	panel.set_editing(false)
	check(not panel.adding() and panel.selected_kerb == "", "not cleared")


func test_adding_selects_and_lists_the_kerb() -> void:
	var panel := _panel()
	check(panel.selected_kerb != "", "not selected")
	panel.refresh()
	check(panel.state_label.text == KerbPanel.COUNT_TEXT % 1, "summary")
	var row: Button = panel.kerb_list.get_child(0)
	check(row.button_pressed and row.text.begins_with("Kerb 1 · Element "), "row: " + row.text)
	check(row.text.ends_with(" · Left · 20 m"), "row end: " + row.text)


func test_list_buttons_select_and_drags_and_removes_edit() -> void:
	var panel := _panel()
	var id: String = panel.selected_kerb
	panel.clear_selection()
	panel.refresh()
	(panel.kerb_list.get_child(0) as Button).pressed.emit()
	check(panel.selected_kerb == id, "list did not select")
	check(panel.move_end(id, false, panel.session.edge(TrackSession.EDGE_LEFT)[20]), "drag refused")
	check(not is_equal_approx(panel.selected_view(panel.session.kerbs())["length"], 20.0), "end did not move")
	var errors: Array[String] = []
	panel.failed.connect(func(m: String) -> void: errors.append(m))
	check(not panel.move_end("k99", true, Vector2.ZERO) and errors.size() == 1, "unknown kerb dragged")
	check(panel.remove_selected() and panel.session.kerbs().is_empty(), "remove")
	check(panel.selected_view([]).is_empty(), "selected view")


func test_refresh_drops_a_vanished_selection() -> void:
	var panel := _panel()
	panel.session.remove_kerb(panel.selected_kerb)
	panel.refresh()
	check(panel.selected_kerb == "", "kept a removed kerb")


func test_row_text_names_the_kerb_by_number_element_side_and_length() -> void:
	var kerb := {"number": 3, "element": 5, "side": "right", "length": 27.0}
	check(KerbPanel.row_text(kerb) == "Kerb 3 · Element 5 · Right · 27 m", "row: " + KerbPanel.row_text(kerb))


func test_refresh_reuses_the_list_buttons_and_drops_extra_ones() -> void:
	var panel := _panel()
	check(panel.place_defaults(), "defaults refused")
	panel.refresh()
	var first: Button = panel.kerb_list.get_child(0)
	panel.refresh()
	check(panel.kerb_list.get_child(0) == first, "button rebuilt on refresh")
	# A removed kerb takes its button with it; the rest keep theirs, with new ids.
	var id: String = panel.session.kerbs()[0]["id"]
	panel.select_kerb(id)
	check(panel.remove_selected(), "remove")
	panel.refresh()
	check(panel.kerb_list.get_child_count() == 3 and panel.kerb_list.get_child(0) == first, "list not trimmed")
	check(first.get_meta(KerbPanel.KERB_ID_META) == panel.session.kerbs()[0]["id"], "stale id")
	first.pressed.emit()
	check(panel.selected_kerb == panel.session.kerbs()[0]["id"], "reused button selects the wrong kerb")
	_list_button_is_a_toggle(panel._list_button())


## A new list button toggles and lines its text up on the left.
func _list_button_is_a_toggle(button: Button) -> void:
	check(button.toggle_mode and button.alignment == HORIZONTAL_ALIGNMENT_LEFT, "button style")
	button.free()

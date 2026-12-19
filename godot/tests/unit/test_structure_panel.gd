## Unit tests for ui/structure_panel.gd.
extends "res://tests/unit_test.gd"

const StructurePanel := preload("res://ui/structure_panel.gd")
const Helpers := preload("res://tests/helpers.gd")


## A panel on the stadium, adding on, with a grandstand added (selected) when `with_one`.
func _panel(with_one := true) -> VBoxContainer:
	var panel: VBoxContainer = add(StructurePanel.new())
	panel.setup(Helpers.stadium())
	panel.set_editing(true)
	panel.add_button.button_pressed = true
	if with_one:
		check(panel.add_structure(Vector2(100, 80)), "structure not added")
	return panel


func test_a_plain_track_shows_no_structures() -> void:
	var panel := _panel(false)
	check(panel.state_label.text == StructurePanel.NONE_TEXT, "summary")
	check(panel.structure_list.get_child_count() == 0, "list")
	check(panel.category_picker.item_count == TrackSession.decor_category_labels().size(), "categories from the core")
	check(panel.kind_picker.item_count == TrackSession.decor_kind_labels("structures").size(), "kinds from the core")


func test_adding_places_the_chosen_kind_selects_and_ends_adding() -> void:
	var panel := _panel(false)
	panel.kind_picker.select(TrackSession.structure_kind_names().find("gantry"))
	check(panel.chosen_kind() == "gantry", "chosen kind")
	panel.refresh()
	check(panel.adding() and panel.add_button.text == StructurePanel.ADDING_TEXT, "prompt")
	check(panel.add_structure(Vector2(100, 80)), "not added")
	check(panel.selected_structure != "" and not panel.adding(), "not selected or still adding")
	var structure: Dictionary = panel.session.structures()[0]
	check(structure["kind"] == "gantry" and structure["at"] == Vector2(100, 80), "wrong structure: %s" % structure)
	panel.refresh()
	check(panel.state_label.text == StructurePanel.COUNT_TEXT % 1, "summary")
	var row: Button = panel.structure_list.get_child(0)
	check(row.button_pressed and row.text.begins_with("1 · Gantry"), "row: " + row.text)
	check(panel.add_button.text == StructurePanel.ADD_TEXT, "idle text")


func test_a_refused_structure_reports_why() -> void:
	var panel := _panel(false)
	var errors: Array[String] = []
	panel.failed.connect(func(m: String) -> void: errors.append(m))
	check(not panel.add_structure(Vector2(1.0e9, 0)) and errors.size() == 1, "an absurd position was accepted")


func test_list_moves_and_removes_edit() -> void:
	var panel := _panel()
	var id: String = panel.selected_structure
	panel.clear_selection()
	panel.refresh()
	(panel.structure_list.get_child(0) as Button).pressed.emit()
	check(panel.selected_structure == id, "list did not select")
	check(panel.move_structure(id, Vector2(5, 6)), "move refused")
	check(panel.selected_view(panel.session.structures())["at"] == Vector2(5, 6), "did not move")
	check(panel.remove_selected() and panel.session.structures().is_empty(), "remove")
	check(panel.selected_view([]).is_empty(), "selected view")


func test_turning_editing_off_drops_selection_and_adding() -> void:
	var panel := _panel()
	panel.add_button.set_pressed_no_signal(true)
	panel.set_editing(false)
	check(panel.selected_structure == "" and not panel.adding() and not panel.editing(), "kept state")
	panel.refresh()
	check(panel.add_button.disabled, "add enabled while not editing")


func test_a_structure_that_is_gone_is_deselected() -> void:
	var panel := _panel()
	panel.session.remove_structure(panel.selected_structure)
	panel.refresh()
	check(panel.selected_structure == "", "gone structure still selected")


func test_row_text_names_the_kind_and_size() -> void:
	var row := StructurePanel.row_text({"number": 2, "kind": "wall", "widthM": 30.0, "depthM": 0.6})
	check(row == "2 · Wall · 30 × 1 m", "row: " + row)
	check(StructurePanel.row_text({"number": 1, "kind": "castle", "widthM": 1.0, "depthM": 1.0}).contains("castle"), "unknown kind")


func test_choosing_a_category_lists_its_kinds_and_places_one() -> void:
	var panel := _panel(false)
	var signs := TrackSession.decor_category_names().find("signs")
	panel.category_picker.select(signs)
	panel._fill_kinds()
	check(panel.chosen_category() == "signs", "category")
	check(panel.kind_picker.item_count == TrackSession.decor_kind_names("signs").size(), "kinds not refilled")
	check(panel.chosen_kind() == "brakingBoard", "first sign kind: " + panel.chosen_kind())
	check(panel.add_structure(Vector2(40, 40)), "sign not added")
	var item: Dictionary = panel.session.structures()[0]
	check(item["kind"] == "brakingBoard" and item["category"] == "signs" and item["face"]["text"] == "100", "wrong item: %s" % item)


func test_a_category_with_no_kinds_cannot_add() -> void:
	var panel := _panel(false)
	var custom := TrackSession.decor_category_names().find("custom")
	panel.category_picker.select(custom)
	panel._fill_kinds()
	check(panel.chosen_kind() == "" and panel.kind_picker.disabled, "kinds in custom")
	check(panel.add_button.disabled, "add enabled with nothing to add")

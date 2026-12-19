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


func test_auto_place_shows_the_plan_first_and_changes_nothing() -> void:
	var panel := _panel(false)
	check(panel.propose_auto_place(TrackSession.auto_place_all_name()), "no plan")
	check(panel.auto_plan_label.visible and panel.auto_apply_button.visible, "plan row hidden")
	check(panel.auto_plan_label.text.begins_with("Keeps 0, replaces 0, adds "), "counts: " + panel.auto_plan_label.text)
	check(panel.session.structures().is_empty(), "the plan changed the track")


func test_applying_adds_the_items_as_one_undo_step_and_shows_them() -> void:
	var panel := _panel(false)
	panel.propose_auto_place("lighting")
	check(panel.apply_auto_place(), "not applied")
	var made: Array = panel.session.structures()
	check(not made.is_empty() and made[0]["kind"] == "lightPole", "wrong items: %s" % [made])
	check(not panel.auto_plan_label.visible and panel.auto_category == "", "plan row stays")
	check(panel.editing(), "items not shown")
	check(panel.session.undo(), "no undo step")
	check(panel.session.structures().is_empty(), "undo left items")


func test_another_layout_counts_up_and_cancel_forgets_the_plan() -> void:
	var panel := _panel(false)
	panel.propose_auto_place("lighting")
	panel.auto_another_button.pressed.emit()
	check(panel.auto_seed == 1 and panel.auto_category == "lighting", "seed not counted")
	panel.cancel_auto_place()
	check(panel.auto_seed == 0 and panel.auto_category == "" and not panel.auto_plan_label.visible, "not cancelled")


func test_a_second_run_reports_what_it_would_replace() -> void:
	var panel := _panel(false)
	panel.propose_auto_place("lighting")
	panel.apply_auto_place()
	panel.propose_auto_place("lighting")
	check(panel.auto_plan_label.text.begins_with("Keeps 0, replaces "), "replaces: " + panel.auto_plan_label.text)
	check(not panel.auto_plan_label.text.contains("replaces 0"), "nothing to replace")


func test_the_plan_words_name_what_found_no_room() -> void:
	var plan := {"kept": 1, "replaced": 2, "added": 3, "skipped": "4 braking boards"}
	check(StructurePanel.auto_plan_text(plan) == "Keeps 1, replaces 2, adds 3. No room for: 4 braking boards.", "text")
	plan["skipped"] = ""
	check(StructurePanel.auto_plan_text(plan) == "Keeps 1, replaces 2, adds 3.", "text without skipped")


func test_a_bad_category_is_refused_and_leaves_no_plan() -> void:
	var panel := _panel(false)
	check(not panel.propose_auto_place("castles"), "accepted")
	check(panel.auto_category == "" and not panel.auto_plan_label.visible, "plan shown")


func test_the_auto_place_button_names_the_chosen_category() -> void:
	var panel := _panel(false)
	panel.category_picker.select(1)
	panel.refresh()
	check(panel.auto_button.text == "Auto-place Signs and boards", "label: " + panel.auto_button.text)


func test_the_custom_category_loads_models_instead_of_choosing_a_kind() -> void:
	var panel := _panel(false)
	check(not panel.custom.visible and panel.kind_picker.visible, "plain category shows the kinds")
	panel.category_picker.select(TrackSession.decor_category_names().find("custom"))
	panel._fill_kinds()
	check(panel.custom.visible and not panel.kind_picker.visible, "custom shows the loader")
	panel.refresh()
	check(panel.add_button.disabled and panel.auto_button.disabled, "nothing to place, and no Auto-place")
	check(panel.custom.load_file(Helpers.crate_model()), "model not loaded")
	panel.refresh()
	check(not panel.add_button.disabled, "a loaded model can be placed")
	panel.add_button.button_pressed = true
	check(panel.add_structure(Vector2(50, 60)), "not placed")
	var structure: Dictionary = panel.session.structures()[0]
	check(structure["kind"] == "custom" and structure["asset"] == "a1" and panel.selected_structure == structure["id"], "item: %s" % structure)
	check(panel.session.custom_assets().size() == 1, "mesh kept")

## Unit tests for ui/grid_panel.gd.
extends "res://tests/unit_test.gd"

const GridPanel := preload("res://ui/grid_panel.gd")
const Helpers := preload("res://tests/helpers.gd")


## A panel on the stadium.
func _panel() -> VBoxContainer:
	var panel: VBoxContainer = add(GridPanel.new())
	panel.setup(Helpers.stadium())
	return panel


func test_the_card_shows_both_groups_from_the_extension() -> void:
	var panel := _panel()
	check(panel.grid_fields.rows.has("slots") and panel.grid_fields.rows.has("poleSide"), "grid rows")
	check(panel.pit_fields.rows.has("boxes") and panel.pit_fields.rows.has("pitSide"), "pit rows")
	check(not panel.lane_note.visible, "lane note without a lane")
	check(panel.hint.text == GridPanel.HINT_TEXT, "hint")


func test_a_setting_is_an_edit_and_a_bad_one_fails() -> void:
	var panel := _panel()
	var edits := [0]
	var errors: Array[String] = []
	panel.edited.connect(func() -> void: edits[0] += 1)
	panel.failed.connect(func(m: String) -> void: errors.append(m))
	check(panel.set_setting("slots", 6.0), "slots refused")
	check(edits[0] == 1, "no edit reported")
	panel.refresh()
	check(panel.session.start_view()["full_slots"] == 6, "design not applied")
	check(not panel.set_setting("columns", 9.0), "bad columns taken")
	check(errors.size() == 1, "no failure reported")


func test_a_pit_lane_swaps_the_box_settings_for_a_link_to_its_card() -> void:
	var panel := _panel()
	panel.refresh()
	check(panel.pit_fields.visible and not panel.lane_link.visible, "no lane: settings only")
	check(panel.session.add_pit_lane(0) == "", "pit lane")
	panel.refresh()
	check(panel.lane_note.visible and panel.lane_link.visible, "lane note and link hidden")
	check(not panel.pit_fields.visible, "box settings still shown")
	var asked := [0]
	panel.pit_lane_requested.connect(func() -> void: asked[0] += 1)
	panel.lane_link.pressed.emit()
	check(asked[0] == 1, "link did not ask for the Pit lane card")


func test_tabs_split_the_grid_settings_from_the_pit_boxes() -> void:
	var panel := _panel()
	check(panel.tab_bar.tab_count == GridPanel.TABS.size(), "tabs")
	check(panel.grid_box.visible and not panel.pits_box.visible, "opens on the grid")
	check(panel.add_slot_button.visible and not panel.add_box_button.visible, "add slot only")
	panel.tab_bar.current_tab = GridPanel.PITS_TAB
	check(not panel.grid_box.visible and panel.pits_box.visible, "pit tab contents")
	check(panel.add_box_button.visible and not panel.add_slot_button.visible, "add box only")
	panel.show_tab(GridPanel.GRID_TAB)
	check(panel.tab_bar.current_tab == GridPanel.GRID_TAB and panel.grid_box.visible, "back to grid")


func test_mute_wraps_the_label() -> void:
	var label: Label = add(Label.new())
	GridPanel._mute(label)
	check(label.autowrap_mode == TextServer.AUTOWRAP_WORD_SMART, "wrap")
	check(label.has_theme_color_override("font_color"), "colour")


## A panel on the stadium with marker editing on.
func _editing_panel() -> VBoxContainer:
	var panel := _panel()
	panel.set_editing(true)
	panel.refresh()
	return panel


func test_editing_enables_the_add_buttons_and_off_clears_state() -> void:
	var panel := _panel()
	check(panel.add_slot_button.disabled and panel.add_box_button.disabled, "add enabled while off")
	panel.set_editing(true)
	panel.refresh()
	check(not panel.add_slot_button.disabled and not panel.add_box_button.disabled, "add disabled while on")
	panel.select_marker("slot", 1)
	panel.add_box_button.button_pressed = true
	check(panel.adding_kind() == "box", "adding kind")
	panel.set_editing(false)
	check(panel.selected_kind == "" and panel.adding_kind() == "", "state kept after editing off")


func test_only_one_add_button_is_pressed_at_a_time() -> void:
	var panel := _editing_panel()
	panel.add_slot_button.button_pressed = true
	panel.add_box_button.button_pressed = true
	check(not panel.add_slot_button.button_pressed and panel.adding_kind() == "box", "both pressed")


func test_a_marker_is_moved_added_reset_and_removed() -> void:
	var panel := _editing_panel()
	var edits := [0]
	panel.edited.connect(func() -> void: edits[0] += 1)
	var slots: Array = panel.session.start_view()["slots"]
	var target: Vector2 = slots[1]["at"] + Vector2(2, 0)
	check(panel.move_marker("slot", 1, target), "move refused")
	check(panel.session.start_view()["slots"][1]["at"] != slots[1]["at"], "slot not moved")
	panel.select_marker("slot", 1)
	check(panel.reset_selected(), "reset refused")
	check(panel.session.start_view()["slots"][1]["at"] == slots[1]["at"], "slot not put back")
	panel.add_box_button.button_pressed = true
	check(panel.add_marker(target), "add refused")
	check(panel.selected_kind == "box" and panel.selected_index == 12, "added box not selected")
	check(panel.session.start_view()["boxes"].size() == 13, "box not added")
	check(not panel.add_box_button.button_pressed, "still adding")
	check(panel.remove_selected(), "remove refused")
	check(panel.session.start_view()["boxes"].size() == 12 and panel.selected_kind == "", "box not removed")
	check(edits[0] == 4, "edits not reported")


func test_a_pit_lane_turns_off_adding_boxes_and_a_gone_marker_is_dropped() -> void:
	var panel := _editing_panel()
	panel.select_marker("slot", 11)
	panel.session.set_grid_setting("slots", 4.0)
	panel.refresh()
	check(panel.selected_kind == "", "a marker that is gone stayed selected")
	check(panel.session.add_pit_lane(0) == "", "pit lane")
	panel.refresh()
	check(panel.add_box_button.disabled and not panel.add_slot_button.disabled, "box add on a lane")


func test_a_refused_edit_is_reported() -> void:
	var panel := _editing_panel()
	var errors: Array[String] = []
	panel.failed.connect(func(m: String) -> void: errors.append(m))
	check(not panel.move_marker("garage", 0, Vector2.ZERO), "bad kind taken")
	check(errors.size() == 1, "no failure reported")

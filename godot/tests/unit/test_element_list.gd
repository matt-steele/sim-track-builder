## Unit tests for ui/element_list.gd.
extends "res://tests/unit_test.gd"

const ElementList := preload("res://ui/element_list.gd")


func _list() -> VBoxContainer:
	var list: VBoxContainer = add(ElementList.new())
	list.setup(TrackSession.new())
	return list


func test_kind_label_capitalises() -> void:
	check(ElementList.kind_label("chicane") == "Chicane", "label")


func test_build_makes_menus_from_the_kinds() -> void:
	var list := _list()
	check(list.add_menu.get_popup().item_count == TrackSession.kind_names().size(), "add menu")
	check(list.insert_menu.get_popup().item_count == TrackSession.kind_names().size(), "insert menu")
	check(list.list.is_inside_tree(), "list missing")


func test_select_selects_without_an_edit() -> void:
	var list := _list()
	var seen := []
	list.edited.connect(func() -> void: seen.append("edited"))
	list.selection_changed.connect(func() -> void: seen.append("selected"))
	list.list.item_selected.emit(2)
	check(list.session.selected() == 2, "not selected")
	check(seen == ["selected"], "got %s" % [seen])


func test_add_at_end_appends() -> void:
	var list := _list()
	check(list.add_at_end(2), "append failed")
	check(list.session.element_count() == 4 and list.session.kind_name(3) == "chicane", "wrong element")


func test_insert_before_prepends_or_inserts() -> void:
	var list := _list()
	check(list.insert_before(1), "prepend failed")
	check(list.session.kind_name(0) == "corner", "not prepended")
	list.session.select(2)
	check(list.insert_before(2) and list.session.kind_name(2) == "chicane", "not inserted")


func test_delete_selected_removes_or_fails() -> void:
	var list := _list()
	check(not list.delete_selected(), "deleted with nothing selected")
	list.session.select(0)
	check(list.delete_selected() and list.session.element_count() == 2, "not deleted")


func test_refresh_lists_summaries_and_selection() -> void:
	var list := _list()
	list.refresh()
	check(list.list.item_count == 3, "rows")
	check(list.list.get_item_text(1).begins_with("2. Corner"), "text: " + list.list.get_item_text(1))
	check(list.delete_button.disabled, "delete enabled with no selection")
	list.session.select(1)
	list.refresh()
	check(list.list.is_selected(1) and not list.delete_button.disabled, "selection not shown")


func test_list_height_grows_with_the_track_within_limits() -> void:
	check(ElementList.list_height(0) == ElementList.MIN_ROWS * ElementList.ROW_PX, "minimum")
	check(ElementList.list_height(25) == 25 * ElementList.ROW_PX, "grown")
	check(ElementList.list_height(5000) == ElementList.MAX_ROWS * ElementList.ROW_PX, "capped")


func test_buttons_come_before_the_list_so_they_do_not_move() -> void:
	var list := _list()
	check(list.list.get_index() > list.add_menu.get_parent().get_index(), "list above the buttons")
	var before: float = list.list.custom_minimum_size.y
	list.add_at_end(0)
	list.add_at_end(0)
	check(list.list.custom_minimum_size.y >= before, "list shrank")


func test_duplicate_adds_a_copy_after_the_selection() -> void:
	var list := _list()
	list.session.select(1)
	list.refresh()
	check(list.duplicate_selected() and list.session.element_count() == 4, "no copy")
	check(list.session.selected() == 2, "copy not selected")
	list.session.select(-1)
	list.refresh()
	check(list.duplicate_button.disabled, "duplicate enabled with no selection")


func test_move_selected_swaps_places_and_the_buttons_follow_the_ends() -> void:
	var list := _list()
	list.session.select(0)
	list.refresh()
	check(list.up_button.disabled and not list.down_button.disabled, "first row buttons")
	check(list.move_selected(1) and list.session.selected() == 1, "not moved down")
	check(list.session.kind_name(0) == "corner", "order not changed")
	list.refresh()
	check(list.move_selected(-1) and list.session.selected() == 0, "not moved up")
	list.session.select(2)
	list.refresh()
	check(list.down_button.disabled and not list.up_button.disabled, "last row buttons")
	check(not list.move_selected(1), "moved past the end")


func test_split_needs_a_straight_and_starts_in_the_middle() -> void:
	var list := _list()
	list.session.select(1)
	list.refresh()
	check(list.split_button.disabled and not list.can_split(), "corner can be split")
	list.set_splitting(true)
	check(not list.splitting() and list.split_marker().is_empty(), "split mode on for a corner")
	list.session.select(0)
	list.refresh()
	check(not list.split_button.disabled, "straight cannot be split")
	list.set_splitting(true)
	list.refresh()
	check(list.splitting() and list.split_row.visible and not list.split_marker().is_empty(), "split mode off")
	check_near(list.split_fraction, 0.5, "marker start", 1e-9)


func test_the_marker_moves_by_distance_and_by_map_point() -> void:
	var list := _list()
	list.session.select(0)
	list.refresh()
	list.set_splitting(true)
	var length: float = list._straight_length()
	list.set_split_distance(length / 4.0)
	check_near(list.split_fraction, 0.25, "typed distance", 1e-9)
	check_near(list.split_distance(), length / 4.0, "distance read back", 1e-9)
	var marker: Dictionary = list.split_marker()
	list.split_to_point((marker["left"] + marker["right"]) / 2.0)
	check_near(list.split_fraction, 0.25, "dragged point", 1e-3)
	var far: Dictionary = list.session.split_marker(0, 0.9)
	list.split_to_point((far["left"] + far["right"]) / 2.0)
	check_near(list.split_fraction, 0.9, "dragged elsewhere", 1e-3)
	list.session.select(1)
	list.set_split_distance(10.0)
	check_near(list.split_fraction, 0.9, "distance applied to a corner", 1e-3)


func test_split_selected_cuts_the_straight_and_leaves_split_mode() -> void:
	var list := _list()
	list.session.select(0)
	list.refresh()
	list.set_splitting(true)
	list.set_split_distance(list._straight_length() / 4.0)
	list.refresh()
	check(list.split_selected() and list.session.element_count() == 4, "not split")
	check(not list.split_button.button_pressed, "still splitting")
	check(list.session.kind_name(0) == "straight" and list.session.kind_name(1) == "straight", "halves")
	# Cutting too close to an end is refused and keeps split mode.
	list.session.select(0)
	list.refresh()
	list.set_splitting(true)
	list.set_split_distance(0.01)
	var errors := []
	list.failed.connect(func(message: String) -> void: errors.append(message))
	check(not list.split_selected() and errors.size() == 1, "short half accepted")
	check(list.split_button.button_pressed, "split mode left after a refusal")


func test_choosing_another_element_ends_split_mode() -> void:
	var list := _list()
	list.session.select(0)
	list.refresh()
	list.set_splitting(true)
	list.session.select(2)
	list.refresh()
	check(not list.split_button.button_pressed and not list.split_row.visible, "split mode kept")
	check_near(list.split_fraction, 0.5, "marker not reset", 1e-9)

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

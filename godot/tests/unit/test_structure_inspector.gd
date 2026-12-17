## Unit tests for ui/structure_inspector.gd.
extends "res://tests/unit_test.gd"

const StructurePanel := preload("res://ui/structure_panel.gd")
const StructureInspector := preload("res://ui/structure_inspector.gd")
const Helpers := preload("res://tests/helpers.gd")


## An inspector over a card on the stadium with one structure added and selected.
func _inspector() -> VBoxContainer:
	var panel: VBoxContainer = add(StructurePanel.new())
	panel.setup(Helpers.stadium())
	panel.set_editing(true)
	panel.add_structure(Vector2(100, 80))
	var inspector: VBoxContainer = add(StructureInspector.new())
	inspector.structure_panel = panel
	inspector.setup(panel.session)
	return inspector


func test_shows_the_selected_structure_and_hides_without_one() -> void:
	var inspector := _inspector()
	check(inspector.visible, "hidden with a selection")
	check(inspector.title.text == StructureInspector.TITLE_TEXT % 1, "title")
	check(inspector.where_label.text == "At 100 m east, 80 m south", "where: " + inspector.where_label.text)
	check(StructureInspector.where_text(Vector2(-3, -40)) == "At 3 m west, 40 m north", "west and north")
	check(inspector.kind_picker.selected == 0, "kind")
	check(inspector.spins["widthM"].value == 60.0, "width")
	check(inspector.spins["heightM"].max_value == TrackSession.structure_field_range("heightM").y, "range from the core")
	check(inspector.spins["rotationDeg"].max_value == 360.0, "turn range from the core")
	inspector.structure_panel.clear_selection()
	inspector.refresh()
	check(not inspector.visible, "shown without a selection")


func test_boxes_edit_the_structure_and_remove_removes_it() -> void:
	var inspector := _inspector()
	inspector.spins["widthM"].value = 40.0
	inspector.spins["rotationDeg"].value = 90.0
	var structure: Dictionary = inspector.session.structures()[0]
	check(structure["widthM"] == 40.0 and structure["rotationDeg"] == 90.0, "not edited: %s" % structure)
	check(not inspector.set_number("widthM", 0.0), "bad width accepted")
	check(inspector.structure_id() == structure["id"], "id")
	inspector.remove_button.pressed.emit()
	check(inspector.session.structures().is_empty(), "not removed")


func test_the_collision_box_toggles_and_shows_the_state() -> void:
	var inspector := _inspector()
	check(inspector.collides_box.button_pressed, "not solid by default")
	inspector.collides_box.button_pressed = false
	check(not inspector.session.structures()[0]["collides"], "not switched off")
	inspector.refresh()
	check(not inspector.collides_box.button_pressed, "box not refreshed")
	check(inspector.set_collides(true) and inspector.session.structures()[0]["collides"], "not switched on")


func test_the_road_box_toggles_and_shows_the_state() -> void:
	var inspector := _inspector()
	check(not inspector.on_road_box.button_pressed, "on the road by default")
	inspector.on_road_box.button_pressed = true
	check(inspector.session.structures()[0]["onRoad"], "not switched on")
	inspector.refresh()
	check(inspector.on_road_box.button_pressed, "box not refreshed")
	check(inspector.set_on_road(false) and not inspector.session.structures()[0]["onRoad"], "not switched off")


func test_the_kind_picker_changes_the_kind() -> void:
	var inspector := _inspector()
	var index := TrackSession.structure_kind_names().find("building")
	check(inspector.set_kind(index), "refused")
	check(inspector.session.structures()[0]["kind"] == "building", "kind not changed")
	inspector.refresh()
	check(inspector.kind_picker.selected == index, "picker not refreshed")

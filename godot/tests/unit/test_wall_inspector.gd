## Unit tests for ui/wall_inspector.gd.
extends "res://tests/unit_test.gd"

const WallPanel := preload("res://ui/wall_panel.gd")
const WallInspector := preload("res://ui/wall_inspector.gd")
const Helpers := preload("res://tests/helpers.gd")


## An inspector and its Walls card on the stadium, with one wall added and selected.
func _inspector() -> VBoxContainer:
	var panel: VBoxContainer = add(WallPanel.new())
	var session := Helpers.stadium()
	panel.setup(session)
	panel.set_editing(true)
	panel.add_button.button_pressed = true
	var centre: PackedVector2Array = session.edge(0)
	panel.tapped(centre[2])
	panel.tapped(centre[10])
	var inspector: VBoxContainer = add(WallInspector.new())
	inspector.wall_panel = panel
	inspector.setup(session)
	return inspector


func test_shows_the_selected_wall_and_hides_without_one() -> void:
	var inspector := _inspector()
	check(inspector.visible, "hidden with a selection")
	check(inspector.title.text == WallInspector.TITLE_TEXT % 1, "title")
	check(inspector.kind_picker.selected == 0 and inspector.side_picker.selected == 1, "kind or side")
	check_near(inspector.offset_spin.value, 3.0, "gap")
	check(not inspector.error_label.visible, "error shown")
	inspector.wall_panel.clear_selection()
	inspector.refresh()
	check(not inspector.visible, "shown without a selection")


func test_every_control_edits_the_wall() -> void:
	var inspector := _inspector()
	check(inspector.set_kind(2), "kind")
	check(inspector.set_side(0), "side")
	check(inspector.set_height(1.5), "height")
	check(inspector.set_gap(6.0), "gap")
	inspector.refresh()
	var wall: Dictionary = inspector.session.walls()[0]
	check(wall["kind"] == "armco" and wall["side"] == "left", "kind or side not set")
	check_near(wall["height"], 1.5, "height")
	check_near(wall["offset"], 6.0, "gap")
	check(not inspector.set_height(99.0), "a bad height was accepted")
	inspector.remove_button.pressed.emit()
	check(inspector.session.walls().is_empty(), "not removed")


func test_a_map_wall_has_no_side_or_gap() -> void:
	var inspector := _inspector()
	var id: String = inspector.session.add_free_wall("armco", PackedVector2Array([Vector2(500, 500), Vector2(530, 500)]))["id"]
	inspector.wall_panel.select_wall(id)
	inspector.refresh()
	check(inspector.visible and not inspector.side_picker.visible and not inspector.offset_row.visible, "road rows shown")
	check(inspector.set_kind(3) and inspector.set_height(2.0), "kind or height refused")
	inspector.wall_panel.select_wall(inspector.session.walls()[0]["id"])
	inspector.refresh()
	check(inspector.side_picker.visible and inspector.offset_row.visible, "road rows hidden for a road wall")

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


func test_a_metal_barrier_takes_energy_diffusion_layers_and_an_ad() -> void:
	var inspector := _inspector()
	# A concrete wall shows neither control.
	check(not inspector.layers_picker.visible and not inspector.ad_check.visible, "layers shown on concrete")
	check(inspector.set_kind(2), "kind")
	inspector.refresh()
	check(inspector.layers_picker.visible and not inspector.ad_check.visible, "layers row or ad switch wrong")
	check(inspector.layers_picker.item_count == TrackSession.wall_max_layers() + 1, "layer choices")
	check(inspector.set_layers(2), "layers")
	inspector.refresh()
	check(inspector.ad_check.visible and inspector.layers_picker.selected == 2, "ad switch hidden with layers")
	check(inspector.set_ad(true), "ad")
	inspector.refresh()
	var wall: Dictionary = inspector.session.walls()[0]
	check(wall["layers"] == 2 and wall["ad"] and inspector.ad_check.button_pressed, "layers or ad not set")
	check(wall["thickness"] > 1.0, "layers add no thickness")
	# Back to another kind drops them.
	check(inspector.set_kind(0), "kind back")
	inspector.refresh()
	check(inspector.session.walls()[0]["layers"] == 0 and not inspector.layers_picker.visible, "layers kept on concrete")


func test_a_map_wall_has_no_layers() -> void:
	var inspector := _inspector()
	var id: String = inspector.session.add_free_wall("armco", PackedVector2Array([Vector2(500, 500), Vector2(530, 500)]))["id"]
	inspector.wall_panel.select_wall(id)
	inspector.refresh()
	check(not inspector.layers_picker.visible and not inspector.ad_check.visible, "layers shown on a map wall")
	check(inspector.session.set_wall_layers(id, 1, false) != "", "a map wall took layers")

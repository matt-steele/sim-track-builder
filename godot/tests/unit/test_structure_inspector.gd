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
	check(is_equal_approx(inspector.spins["widthM"].value, 60.0), "width")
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
	check(is_equal_approx(structure["widthM"], 40.0) and structure["rotationDeg"] == 90.0, "not edited: %s" % structure)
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


func test_a_sign_shows_its_text_and_the_preview_and_typing_edits_it() -> void:
	var inspector := _inspector()
	check(not inspector.sign_box.visible, "sign section shown for a grandstand")
	inspector.set_kind(TrackSession.structure_kind_names().find("brakingBoard"))
	inspector.refresh()
	check(inspector.sign_box.visible and inspector.sign_text.text == "100", "sign text not shown")
	check(inspector.sign_preview.strokes["lines"].size() == 3 and inspector.sign_preview.strokes["width"] > 1.0, "preview strokes")
	inspector.sign_text.text = "50"
	inspector.sign_text.text_changed.emit("50")
	check(inspector.session.structures()[0]["face"]["text"] == "50", "text not applied")
	inspector.ink_button.color = Color.html("#ff0000")
	inspector.ink_button.color_changed.emit(Color.html("#ff0000"))
	check(inspector.session.structures()[0]["face"]["ink"] == "#ff0000", "ink not applied")
	inspector.set_kind(TrackSession.structure_kind_names().find("cone"))
	inspector.refresh()
	check(not inspector.sign_box.visible, "sign section kept for a cone")


func test_text_that_cannot_be_drawn_is_refused_and_not_saved() -> void:
	var inspector := _inspector()
	inspector.set_kind(TrackSession.structure_kind_names().find("brakingBoard"))
	inspector.refresh()
	var errors: Array[String] = []
	inspector.failed.connect(func(m: String) -> void: errors.append(m))
	inspector.sign_text.text = "5~"
	check(not inspector.set_face() and errors.size() == 1, "bad text accepted")
	check(inspector.session.structures()[0]["face"]["text"] == "100", "bad text saved")


func test_the_lock_box_locks_and_the_origin_is_shown() -> void:
	var inspector := _inspector()
	check(not inspector.locked_box.button_pressed and inspector.origin_label.text == StructureInspector.ORIGIN_HAND_TEXT, "start state")
	inspector.locked_box.button_pressed = true
	check(inspector.session.structures()[0]["locked"], "not locked")
	inspector.refresh()
	check(inspector.locked_box.button_pressed, "box not refreshed")


## An inspector with a hoarding selected, and a small PNG file to show on it.
func _hoarding_inspector() -> Array:
	var inspector := _inspector()
	var panel: VBoxContainer = inspector.structure_panel
	inspector.session.remove_structure(panel.selected_structure)
	var added: Dictionary = inspector.session.add_structure_at("hoarding", Vector2(10, 10))
	panel.select_structure(added["id"])
	var folder := Helpers.temp_folder("sign-image")
	var path := folder.path_join("logo.png")
	var picture := Image.create(2, 2, false, Image.FORMAT_RGBA8)
	picture.fill(Color.RED)
	picture.save_png(path)
	return [inspector, path, folder]


func test_a_hoarding_takes_a_picture_and_gives_it_back() -> void:
	var made := _hoarding_inspector()
	var inspector: VBoxContainer = made[0]
	inspector.refresh()
	check(inspector.image_button.visible and not inspector.image_clear_button.visible, "picture buttons")
	check(inspector.sign_preview.visible and not inspector.image_rect.visible, "lettering preview first")
	check(inspector.set_image(made[1]), "picture refused")
	inspector.refresh()
	check(inspector.image_rect.visible and inspector.image_rect.texture != null, "picture not shown")
	check(inspector.image_label.text.contains("logo.png"), "name: " + inspector.image_label.text)
	check(not inspector.sign_preview.visible and inspector.image_clear_button.visible, "lettering preview still shown")
	check(inspector.clear_image(), "not cleared")
	inspector.refresh()
	check(inspector.sign_preview.visible and not inspector.image_rect.visible, "lettering not back")
	Helpers.remove_folder(made[2])


func test_a_bad_picture_reports_why_and_a_plain_item_has_no_picture_controls() -> void:
	var made := _hoarding_inspector()
	var inspector: VBoxContainer = made[0]
	var errors: Array[String] = []
	inspector.failed.connect(func(m: String) -> void: errors.append(m))
	check(not inspector.set_image("/no/such/picture.png") and errors.size() == 1, "bad file accepted")
	inspector.session.set_structure_kind(inspector.structure_id(), "cone")
	inspector.refresh()
	check(not inspector.image_button.visible, "a cone offers a picture")
	Helpers.remove_folder(made[2])


func test_a_custom_item_has_no_kind_or_collision_to_set() -> void:
	var inspector := _inspector()
	check(inspector.session.has_loaded_mesh() == false, "nothing loaded")
	check(inspector.session.load_custom_mesh(Helpers.crate_model())["error"] == "", "model")
	var placed: Dictionary = inspector.session.place_loaded_mesh(Vector2(50, 50))
	inspector.structure_panel.select_structure(placed["id"])
	inspector.refresh()
	check(not inspector.kind_picker.visible and not inspector.collides_box.visible, "custom shows kind or collision")
	inspector.structure_panel.select_structure(inspector.session.structures()[0]["id"])
	inspector.refresh()
	check(inspector.kind_picker.visible and inspector.collides_box.visible, "plain item lost them")

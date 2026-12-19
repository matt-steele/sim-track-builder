## Unit tests for ui/kerb_inspector.gd.
extends "res://tests/unit_test.gd"

const KerbPanel := preload("res://ui/kerb_panel.gd")
const KerbInspector := preload("res://ui/kerb_inspector.gd")
const Helpers := preload("res://tests/helpers.gd")


## An inspector over a card on the stadium with one kerb added and selected.
func _inspector() -> VBoxContainer:
	var panel: VBoxContainer = add(KerbPanel.new())
	panel.setup(Helpers.stadium())
	panel.add_kerb(panel.session.edge(TrackSession.EDGE_LEFT)[10])
	var inspector: VBoxContainer = add(KerbInspector.new())
	inspector.kerb_panel = panel
	inspector.setup(panel.session)
	return inspector


func test_shows_the_selected_kerb_and_hides_without_one() -> void:
	var inspector := _inspector()
	check(inspector.visible, "hidden with a selection")
	check(inspector.title.text == KerbInspector.TITLE_TEXT % 1, "title")
	check(inspector.length_label.text == "20.0 m long", "length: " + inspector.length_label.text)
	check(inspector.side_menu.selected == 0, "side")
	check(inspector.profile_menu.item_count == TrackSession.kerb_profiles().size(), "profiles from the core")
	check(inspector.profile_menu.get_item_text(1) == TrackSession.kerb_profile_labels()[1], "labels from the core")
	check(inspector.width_spin.max_value == TrackSession.kerb_max_width(), "width range from the core")
	check(inspector.width_spin.min_value == TrackSession.kerb_min_width(), "width range from the core")
	check(inspector.height_spin.max_value == TrackSession.kerb_max_height(), "height range from the core")
	inspector.kerb_panel.clear_selection()
	inspector.refresh()
	check(not inspector.visible, "shown without a selection")


func test_controls_edit_the_kerb_and_remove_removes_it() -> void:
	var inspector := _inspector()
	inspector.width_spin.value = 1.5
	inspector.height_spin.value = 0.1
	inspector.side_menu.item_selected.emit(1)
	inspector.profile_menu.item_selected.emit(2)
	var kerb: Dictionary = inspector.session.kerbs()[0]
	check(kerb["width"] == 1.5 and is_equal_approx(kerb["height"], 0.1), "not sized: %s" % kerb)
	check(kerb["side"] == "right" and kerb["profile"] == TrackSession.kerb_profiles()[2], "not changed: %s" % kerb)
	check(not inspector.set_width(99.0), "bad width accepted")
	check(inspector.set_side("left") and inspector.set_profile("flat"), "side or profile refused")
	check(inspector.set_height(0.0), "zero height refused")
	inspector.remove_button.pressed.emit()
	check(inspector.session.kerbs().is_empty(), "not removed")


func test_labelled_rows_hold_their_control() -> void:
	var spin := SpinBox.new()
	var row: HBoxContainer = add(KerbInspector._labelled("Width", spin))
	check(row.get_child_count() == 2 and row.get_child(1) == spin, "row")


func test_the_profile_editor_edits_the_kerbs_points() -> void:
	var inspector := _inspector()
	var start: PackedVector2Array = inspector.session.kerbs()[0]["points"]
	check(inspector.profile_editor.points == start, "editor shows the kerb's points")
	check(inspector.profile_editor.max_points == TrackSession.kerb_limits()["points"], "limit from the core")
	check(inspector.set_points(PackedVector2Array([Vector2(0.3, 1.0), Vector2(0.7, 0.2)])), "points refused")
	var kerb: Dictionary = inspector.session.kerbs()[0]
	check(kerb["profile"] == "custom" and kerb["points"].size() == 2, "not custom: %s" % kerb)
	check(not inspector.set_points(PackedVector2Array([Vector2(2.0, 1.0)])), "bad point accepted")


func test_ribs_controls_turn_ribs_on_and_set_their_numbers() -> void:
	var inspector := _inspector()
	check(not inspector.session.kerbs()[0]["ribbed"], "ribbed by default")
	var limits := TrackSession.kerb_limits()
	check(inspector.rib_height_spin.max_value > 0.0 and limits["rib_height"].y > 0.0, "ranges from the core")
	inspector.ribbed_check.button_pressed = true
	var kerb: Dictionary = inspector.session.kerbs()[0]
	check(kerb["ribbed"], "ribs not on")
	inspector.rib_width_spin.show_metric(0.2)
	check(inspector.set_ribs(), "ribs refused")
	check_near(inspector.session.kerbs()[0]["rib_width"], 0.2, "width")
	inspector.ribbed_check.button_pressed = false
	check(not inspector.session.kerbs()[0]["ribbed"], "ribs not off")


func test_colour_controls_add_remove_and_reset_the_pattern() -> void:
	var inspector := _inspector()
	check(inspector.colour_row.get_child_count() == 2, "default is two colours")
	check(inspector.add_colour(), "add refused")
	inspector.refresh()
	check(inspector.colour_row.get_child_count() == 3, "third colour")
	check(inspector.session.kerbs()[0]["custom_colours"], "not custom")
	inspector.colour_row.get_child(0).color = Color(0.0, 0.0, 1.0)
	inspector.colour_row.get_child(0).color_changed.emit(Color(0.0, 0.0, 1.0))
	check(inspector.session.kerbs()[0]["colours"][0] == Color.BLUE, "colour not set")
	inspector.band_spin.show_metric(0.5)
	check(inspector.set_colours(inspector._colours()), "band refused")
	check_near(inspector.session.kerbs()[0]["band"], 0.5, "band")
	check(inspector.remove_colour(), "remove refused")
	inspector.refresh()
	check(not inspector.remove_colour(), "removed below the least")
	check(inspector.reset_colours(), "reset refused")
	inspector.refresh()
	check(not inspector.session.kerbs()[0]["custom_colours"] and inspector.colour_row.get_child_count() == 2, "default not back")
	while inspector.session.kerbs()[0]["colours"].size() < int(TrackSession.kerb_limits()["colours"].y):
		inspector.add_colour()
		inspector.refresh()
	check(not inspector.add_colour(), "added past the most")


func test_my_presets_save_apply_and_delete_the_kerbs_look() -> void:
	var inspector := _inspector()
	var s: TrackSession = inspector.session
	check(inspector.set_width(2.5) and inspector.set_height(0.1), "size refused")
	inspector.presets_row.name_edit.text = "Big"
	inspector.presets_row.save_button.pressed.emit()
	check(s.user_kerb_presets() == PackedStringArray(["Big"]), "not saved")
	check(inspector.set_width(1.0), "width refused")
	inspector.presets_row.menu.item_selected.emit(1)
	check_near(s.kerbs()[0]["width"], 2.5, "width not restored")
	check_near(s.kerbs()[0]["height"], 0.1, "height not restored")
	inspector.presets_row.delete_button.pressed.emit()
	check(s.user_kerb_presets().is_empty(), "not deleted")

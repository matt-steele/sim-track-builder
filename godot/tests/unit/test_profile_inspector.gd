## Unit tests for ui/profile_inspector.gd.
extends "res://tests/unit_test.gd"

const ProfilePanel := preload("res://ui/profile_panel.gd")
const ProfileInspector := preload("res://ui/profile_inspector.gd")
const Helpers := preload("res://tests/helpers.gd")


## An inspector with its panel on the stadium, one slice added and selected.
func _inspector() -> VBoxContainer:
	var s := Helpers.stadium()
	var panel: VBoxContainer = add(ProfilePanel.new())
	panel.setup(s)
	var inspector: VBoxContainer = add(ProfileInspector.new())
	inspector.profile_panel = panel
	inspector.setup(s)
	panel.add_slice(s.edge(TrackSession.EDGE_CENTRE)[20], 1.0)
	inspector.refresh()
	return inspector


func test_hidden_without_a_selection() -> void:
	var inspector := _inspector()
	inspector.profile_panel.clear_selection()
	inspector.selected_point = 1
	inspector.refresh()
	check(not inspector.visible and inspector.selected_point == -1, "shown")


func test_shows_the_slice_its_preset_and_curve() -> void:
	var inspector := _inspector()
	check(inspector.visible, "hidden")
	check(inspector.title.text == "SLICE 1", "title: " + inspector.title.text)
	check(inspector.where_label.text.begins_with("On element 1"), "where: " + inspector.where_label.text)
	check((inspector.preset_row.get_child(0) as Button).button_pressed, "flat not pressed")
	check(inspector.curve.points.size() == 3 and inspector.curve.curve.size() == ProfileInspector.CURVE_SAMPLES, "curve")
	check(inspector.point_label.text == ProfileInspector.NO_POINT_TEXT, "point text")
	check(inspector.remove_point_button.disabled, "remove enabled")


func test_presets_and_pivots_edit_the_slice() -> void:
	var inspector := _inspector()
	(inspector.preset_row.get_child(1) as Button).pressed.emit()
	check(inspector.session.profile_slices()[0]["preset"] == "crowned", "preset")
	check(inspector.set_pivot(1), "pivot refused")
	inspector.refresh()
	check(inspector.session.profile_slices()[0]["pivot"] == "leftEdge" and inspector.pivot_option.selected == 1, "pivot")


func test_points_move_add_and_remove() -> void:
	var inspector := _inspector()
	check(inspector.move_point(1, 0.2, 0.03), "move refused")
	inspector.refresh()
	# Heights are shown from the centre pivot, so raising the inner point lowers the edges relative to it.
	check_near(inspector.curve.points[1].x, 0.2, "across")
	check(inspector.curve.points[0].y < -0.02, "edges not lowered relative to the centre")
	check(inspector.point_label.text.contains("+20%"), "readout: " + inspector.point_label.text)
	check(inspector.can_remove_point() and not inspector.remove_point_button.disabled, "cannot remove")
	check(inspector.add_point(0.6) and inspector.selected_point == 2, "add")
	var errors: Array[String] = []
	inspector.failed.connect(func(m: String) -> void: errors.append(m))
	check(not inspector.add_point(0.61) and errors.size() == 1, "crowded add accepted")
	check(inspector.remove_point() and inspector.selected_point == -1, "remove")
	inspector.refresh()
	check(inspector.curve.points.size() == 3, "point count")


func test_delete_removes_a_point_then_the_slice() -> void:
	var inspector := _inspector()
	inspector.select_point(1)
	inspector.refresh()
	check(inspector.remove_selected() and inspector.curve.points.size() == 3, "point not removed first")
	inspector.refresh()
	check(inspector.curve.points.size() == 2, "point still there")
	inspector.select_point(0)
	check(not inspector.can_remove_point(), "edge removable")
	check(inspector.remove_selected() and inspector.session.profile_slices().is_empty(), "slice not removed")


func test_remove_slice_button_and_stale_point() -> void:
	var inspector := _inspector()
	inspector.selected_point = 9
	inspector.refresh()
	check(inspector.selected_point == -1, "stale point kept")
	inspector.remove_slice_button.pressed.emit()
	check(inspector.session.profile_slices().is_empty(), "slice not removed")


func test_slider_slides_the_slice_and_shows_its_place() -> void:
	var inspector := _inspector()
	var before: float = inspector.profile_panel.selected_view(inspector.session.profile_slices())["s"]
	check_near(inspector.position_slider.value, before, "slider shows the slice", 0.01)
	check(inspector.position_slider.max_value > before, "slider range")
	inspector.position_slider.value = before + 30.0
	check_near(inspector.session.profile_slices()[0]["s"], before + 30.0, "slid", 1.0)
	check(not inspector.slide_to(NAN), "bad distance accepted")


func test_copy_and_paste_move_a_curve_between_slices() -> void:
	var inspector := _inspector()
	var s: TrackSession = inspector.session
	var first: String = inspector.slice_id()
	check(inspector.paste_button.disabled, "paste offered before a copy")
	inspector.set_preset("camberLeft")
	check(inspector.copy_curve(), "copy refused")
	inspector.refresh()
	check(not inspector.paste_button.disabled, "paste not offered after a copy")
	check(inspector.profile_panel.add_slice(s.edge(TrackSession.EDGE_CENTRE)[120], 1.0), "second slice")
	inspector.set_preset("crowned")
	inspector.refresh()
	check(inspector.slice_id() != first and inspector.paste_curve(), "paste refused")
	check(s.profile_slices()[1]["preset"] == "camberLeft", "curve not pasted")
	inspector.profile_panel.selected_slice = "v9"
	check(not inspector.copy_curve() and not inspector.paste_curve(), "unknown slice")


func test_distance_field_places_the_slice_exactly() -> void:
	var inspector := _inspector()
	inspector.refresh()
	check_near(inspector.distance_spin.metric_value(), inspector.profile_panel.selected_view(inspector.session.profile_slices())["s"], "field shows the place", 0.5)
	inspector.distance_spin.value = 123.0
	check_near(inspector.session.profile_slices()[0]["s"], 123.0, "field slid the slice", 0.6)


func test_duplicate_ahead_copies_the_curve_and_selects_the_copy() -> void:
	var inspector := _inspector()
	var first: String = inspector.slice_id()
	inspector.set_preset("camberRight")
	var s: TrackSession = inspector.session
	var at: float = s.profile_slices()[0]["s"]
	check(inspector.duplicate_ahead(), "duplicate refused")
	var slices: Array = s.profile_slices()
	check(slices.size() == 2 and inspector.slice_id() != first, "copy not selected")
	check_near(slices[1]["s"] - at, inspector.DUPLICATE_AHEAD_M, "copy distance", 1.0)
	check(slices[1]["preset"] == "camberRight", "shape not copied")
	inspector.profile_panel.selected_slice = "v9"
	check(not inspector.duplicate_ahead(), "unknown slice duplicated")


func test_my_presets_save_apply_and_delete_the_slices_cross_section() -> void:
	var inspector := _inspector()
	var s: TrackSession = inspector.session
	var id: String = inspector.slice_id()
	check(inspector.set_preset("camberLeft"), "preset refused")
	var banked: PackedVector2Array = s.profile_points(id)
	inspector.presets_row.name_edit.text = "My banking"
	inspector.presets_row.save_button.pressed.emit()
	check(s.user_profile_presets() == PackedStringArray(["My banking"]), "not saved")
	check(inspector.presets_row.menu.item_count == 2, "menu not refreshed")
	check(inspector.set_preset("flat"), "flat refused")
	check(inspector.apply_user_preset("My banking") == "", "apply refused")
	check(s.profile_points(id) == banked, "points not restored")
	check(inspector.apply_user_preset("nothing") != "", "unknown preset applied")
	inspector.presets_row.chosen = "My banking"
	inspector.presets_row.delete_button.pressed.emit()
	check(s.user_profile_presets().is_empty(), "not deleted")

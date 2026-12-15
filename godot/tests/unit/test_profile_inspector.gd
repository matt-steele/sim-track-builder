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
	panel.add_slice(s.edge(TrackSession.EDGE_CENTRE)[20])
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

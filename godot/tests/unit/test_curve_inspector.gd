## Unit tests for ui/curve_inspector.gd.
extends "res://tests/unit_test.gd"

const TerrainPanel := preload("res://ui/terrain_panel.gd")
const CurveInspector := preload("res://ui/curve_inspector.gd")
const Helpers := preload("res://tests/helpers.gd")


## An inspector over a card on the stadium with a two-point curve drawn, its last point selected.
func _inspector() -> VBoxContainer:
	var panel: VBoxContainer = add(TerrainPanel.new())
	panel.setup(Helpers.stadium())
	panel.set_editing(true)
	panel.curves.draw_button.button_pressed = true
	panel.curves.tap(Vector2(0, -100))
	panel.curves.tap(Vector2(100, -100))
	var inspector: VBoxContainer = add(CurveInspector.new())
	inspector.terrain_panel = panel
	inspector.setup(panel.session)
	return inspector


func test_shows_the_selected_point_and_hides_without_a_curve() -> void:
	var inspector := _inspector()
	check(inspector.visible and inspector.height_row.visible, "hidden with a selection")
	check(inspector.title.text == CurveInspector.TITLE_TEXT % 1, "title")
	check(inspector.point_label.text == "Point 2 of 2 · At 100 m east, 100 m north", inspector.point_label.text)
	check(inspector.height_spin.value == 5.0 and inspector.remove_point_button.visible, "point rows")
	check(inspector.falloff_spin.min_value == TrackSession.land_curve_limits()["min_falloff"], "falloff range from the core")
	inspector.terrain_panel.curves.selected_index = -1
	inspector.refresh()
	check(not inspector.height_row.visible and inspector.point_label.text == CurveInspector.NO_POINT_TEXT % 2, "whole curve")
	inspector.terrain_panel.clear_selection()
	inspector.refresh()
	check(not inspector.visible, "shown without a selection")


func test_boxes_edit_the_curve_and_buttons_remove() -> void:
	var inspector := _inspector()
	inspector.height_spin.value = -2.5
	inspector.top_spin.value = 12.0
	inspector.falloff_spin.value = 70.0
	var curve: Dictionary = inspector.session.land_curves()[0]
	check(curve["heights"][1] == -2.5, "height not set")
	check(curve["top_width"] == 12.0 and curve["falloff"] == 70.0, "shape not set: %s" % curve)
	check(not inspector.set_height(1e9), "bad height accepted")
	inspector.remove_point_button.pressed.emit()
	check(inspector.session.land_curves()[0]["points"].size() == 1, "point not removed")
	inspector.terrain_panel.curves.select(curve["id"], 0)
	inspector.remove_curve_button.pressed.emit()
	check(inspector.session.land_curves().is_empty(), "curve not removed")

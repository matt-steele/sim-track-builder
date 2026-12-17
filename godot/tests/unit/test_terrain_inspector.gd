## Unit tests for ui/terrain_inspector.gd.
extends "res://tests/unit_test.gd"

const TerrainPanel := preload("res://ui/terrain_panel.gd")
const TerrainInspector := preload("res://ui/terrain_inspector.gd")
const Helpers := preload("res://tests/helpers.gd")


## An inspector over a card on the stadium with one point added and selected.
func _inspector() -> VBoxContainer:
	var panel: VBoxContainer = add(TerrainPanel.new())
	panel.setup(Helpers.stadium())
	panel.add_point(Vector2(100, 80))
	var inspector: VBoxContainer = add(TerrainInspector.new())
	inspector.terrain_panel = panel
	inspector.setup(panel.session)
	return inspector


func test_shows_the_selected_point_and_hides_without_one() -> void:
	var inspector := _inspector()
	check(inspector.visible, "hidden with a selection")
	check(inspector.title.text == TerrainInspector.TITLE_TEXT % 1, "title")
	check(inspector.where_label.text == "At 100 m east, 80 m south", "where: " + inspector.where_label.text)
	check(TerrainInspector.where_text(Vector2(-3, -40)) == "At 3 m west, 40 m north", "west and north")
	check(inspector.height_spin.value == 5.0, "height")
	check(inspector.radius_spin.min_value == TrackSession.land_min_radius(), "radius range from the core")
	check(inspector.height_spin.max_value == TrackSession.land_max_height(), "height range from the core")
	inspector.terrain_panel.clear_selection()
	inspector.refresh()
	check(not inspector.visible, "shown without a selection")


func test_warns_while_the_radius_is_under_the_pointed_limit() -> void:
	var inspector := _inspector()
	# A new point has the default radius, which is under the limit.
	check(inspector.warning.visible, "no warning at the default radius")
	check(inspector.warning.text.contains("100"), "limit not named: " + inspector.warning.text)
	# Edits refresh the card through the editor; here it is refreshed by hand.
	inspector.radius_spin.value = TrackSession.land_pointed_radius()
	inspector.refresh()
	check(not inspector.warning.visible, "warning at the limit")
	inspector.radius_spin.value = TrackSession.land_pointed_radius() / 2.0
	inspector.refresh()
	check(inspector.warning.visible, "no warning under the limit")


func test_boxes_edit_the_point_and_remove_removes_it() -> void:
	var inspector := _inspector()
	inspector.height_spin.value = -2.5
	inspector.radius_spin.value = 75.0
	var point: Dictionary = inspector.session.land_points()[0]
	check(point["height"] == -2.5 and point["radius"] == 75.0, "not edited: %s" % point)
	check(not inspector.set_radius(1.0), "bad radius accepted")
	inspector.remove_button.pressed.emit()
	check(inspector.session.land_points().is_empty(), "not removed")

## Unit tests for ui/edge_panel.gd.
extends "res://tests/unit_test.gd"

const EdgePanel := preload("res://ui/edge_panel.gd")
const Helpers := preload("res://tests/helpers.gd")


## A panel on the stadium with edge editing on.
func _panel() -> VBoxContainer:
	var panel: VBoxContainer = add(EdgePanel.new())
	panel.setup(Helpers.stadium())
	panel.set_editing(true)
	return panel


## A map position beside the first straight's left edge (the stadium road is 8 m wide),
## `index` samples along its centreline.
func _beside(panel: VBoxContainer, index: int) -> Vector2:
	var centre: PackedVector2Array = panel.session.edge(0)
	return centre[index] + Vector2(0, -6)


func test_adding_puts_a_point_on_the_edge_and_ends_adding() -> void:
	var panel := _panel()
	check(not panel.adding(), "adding before the button")
	panel.add_button.button_pressed = true
	check(panel.adding(), "button does not start adding")
	check(panel.tapped(_beside(panel, 40)), "point refused")
	check(not panel.adding(), "still adding after the click")
	var trims: Array = panel.session.edge_trims()
	check(trims.size() == 1 and trims[0]["side"] == "left", "trims: %s" % [trims])


func test_a_point_is_dragged_and_removed() -> void:
	var panel := _panel()
	check(panel.tapped(_beside(panel, 40)), "point refused")
	var centre: PackedVector2Array = panel.session.edge(0)
	check(panel.move_point(0, centre[45] + Vector2(0, -5.0)), "move refused")
	check(absf(panel.session.edge_trims()[0]["trim"] - 1.0) < 0.1, "trim %s" % [panel.session.edge_trims()[0]["trim"]])
	check(panel.remove_point(0), "remove refused")
	check(panel.session.edge_trims().is_empty(), "point still there")
	check(not panel.remove_point(0), "removed a point that is gone")


func test_the_card_says_how_many_and_turning_editing_off_stops_adding() -> void:
	var panel := _panel()
	panel.refresh()
	check(panel.state_label.text == EdgePanel.NONE_TEXT, "none: %s" % panel.state_label.text)
	panel.add_button.button_pressed = true
	panel.refresh()
	check(panel.add_button.text == EdgePanel.ADDING_TEXT, "adding text")
	panel.set_editing(false)
	check(not panel.adding(), "adding survives editing off")
	panel.set_editing(true)
	panel.tapped(_beside(panel, 40))
	panel.refresh()
	check(panel.state_label.text == EdgePanel.COUNT_TEXT % 1, "count: %s" % panel.state_label.text)

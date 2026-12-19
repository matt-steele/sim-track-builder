## Unit tests for ui/line_panel.gd.
extends "res://tests/unit_test.gd"

const LinePanel := preload("res://ui/line_panel.gd")
const Helpers := preload("res://tests/helpers.gd")
const LineView := preload("res://ui/line_view.gd")


func _panel(s: TrackSession) -> VBoxContainer:
	var panel: VBoxContainer = add(LinePanel.new())
	panel.setup(s)
	return panel


## The first racing line point of the panel's session.
func _first(panel: VBoxContainer) -> Dictionary:
	return panel.session.line_handles()[0]


func test_build_fills_the_kind_choice_and_starts_idle() -> void:
	var panel := _panel(Helpers.stadium())
	check(panel.kind_choice.item_count == TrackSession.line_kind_names().size(), "kinds")
	check(not panel.editing() and not panel.adding(), "editing at start")
	check(panel.add_button.disabled and panel.remove_button.disabled and panel.reset_button.disabled, "buttons")
	check(panel.state_label.text == LinePanel.STATE_DEFAULT, "state")


func test_set_editing_and_adding() -> void:
	var panel := _panel(Helpers.stadium())
	var changes := [0]
	panel.selection_changed.connect(func() -> void: changes[0] += 1)
	panel.set_editing(true)
	panel.refresh()
	check(Helpers.press(panel.add_button, true), "panel.add_button is enabled")
	panel.refresh()
	check(panel.editing() and panel.adding() and panel.add_button.text == LinePanel.ADDING_TEXT, "adding")
	panel.select_point(_first(panel)["id"])
	panel.set_editing(false)
	check(not panel.adding() and panel.selected_point == "", "editing off keeps state")
	check(changes[0] == 4, "selection changes")


func test_move_reset_and_failures() -> void:
	var panel := _panel(Helpers.stadium())
	var first := _first(panel)
	check(panel.move_point(first["id"], first["at"] + Vector2(1, 1)), "move")
	panel.refresh()
	check(panel.state_label.text == LinePanel.STATE_EDITED and not panel.reset_button.disabled, "edited state")
	check(panel.reset_line() and not panel.session.line_edited(), "reset")
	var errors: Array = []
	panel.failed.connect(func(message: String) -> void: errors.append(message))
	check(not panel.move_point("nope", Vector2.ZERO) and errors.size() == 1, "missing point moved")


func test_add_and_remove_points() -> void:
	var panel := _panel(Helpers.stadium())
	panel.set_editing(true)
	panel.refresh()
	check(Helpers.press(panel.add_button, true), "panel.add_button is enabled")
	panel.kind_choice.selected = 1
	check(panel.add_point(_first(panel)["at"]) and panel.selected_point != "", "add")
	check(not panel.adding(), "still adding after a point was placed")
	panel.refresh()
	check(not panel.remove_button.disabled, "cannot remove the new point")
	check(panel.remove_selected() and panel.selected_point == "", "remove")
	check(not panel.add_point(Vector2(1e5, 1e5)), "added a point off the track")


func test_refresh_drops_a_selection_that_is_gone() -> void:
	var panel := _panel(Helpers.stadium())
	panel.selected_point = "gone"
	panel.refresh()
	check(panel.selected_point == "" and panel.remove_button.disabled, "kept a missing point")


func test_the_legend_names_each_point_kind_in_its_map_colour() -> void:
	var panel: VBoxContainer = add(LinePanel.new())
	panel.setup(Helpers.stadium())
	var legend := panel.get_child(panel.remove_button.get_index() - 1) as HBoxContainer
	check(legend != null and legend.get_child_count() == LinePanel.LEGEND_KINDS.size(), "legend rows")
	for k in LinePanel.LEGEND_KINDS.size():
		var label: Label = legend.get_child(k)
		var kind: String = LinePanel.LEGEND_KINDS[k]
		check(label.text == LinePanel.LEGEND_DOT % kind.capitalize(), "text %s" % label.text)
		check(label.get_theme_color("font_color") == LineView.kind_colour(kind), "colour of %s" % kind)

## Unit tests for ui/performance_panel.gd.
extends "res://tests/unit_test.gd"

const PerformancePanel := preload("res://ui/performance_panel.gd")
const Helpers := preload("res://tests/helpers.gd")


## A performance panel for `s`, with a list that records its edits.
func _panel(s: TrackSession, seen: Array) -> VBoxContainer:
	var panel: VBoxContainer = add(PerformancePanel.new())
	panel.setup(s)
	panel.edited.connect(func() -> void: seen.append("edited"))
	return panel


func test_the_picker_lists_the_extensions_presets_and_starts_on_high() -> void:
	var s := Helpers.stadium()
	var panel := _panel(s, [])
	check(panel.picker.item_count == s.performance_presets().size(), "one item per preset")
	check(panel.preset_at(panel.picker.selected) == "high", "not on the default")
	check(panel.picker.get_item_text(0) == "Low", "label not capitalised")


func test_picking_a_preset_sends_it_and_refresh_shows_an_undo() -> void:
	var seen := []
	var s := Helpers.stadium()
	var panel := _panel(s, seen)
	panel.picker.select(0)
	panel.picker.item_selected.emit(0)
	check(s.performance_preset() == "low" and seen == ["edited"], "pick not sent: %s" % [seen])
	s.undo()
	panel.refresh()
	check(panel.preset_at(panel.picker.selected) == "high", "refresh did not show the undo")

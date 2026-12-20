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


func test_each_override_has_a_box_that_starts_empty() -> void:
	var s := Helpers.stadium()
	var panel := _panel(s, [])
	check(panel.override_edits.size() == s.performance_overrides().size(), "one box per override")
	for key: String in panel.override_edits:
		check(panel.override_edits[key].text == "", "%s not empty at first" % key)
	check(panel.override_edits["maxDrawCalls"].placeholder_text != "", "no hint shown")


func test_submitting_an_override_sends_it_and_an_unchanged_one_sends_nothing() -> void:
	var seen := []
	var s := Helpers.stadium()
	var panel := _panel(s, seen)
	panel.override_edits["maxDrawCalls"].text_submitted.emit("900")
	check(seen == ["edited"], "edit not reported: %s" % [seen])
	check(s.performance_overrides()[1]["value"] == "900", "not saved in the session")
	# The same text again changes nothing, so it is not another undo step.
	panel.override_edits["maxDrawCalls"].text_submitted.emit("900")
	check(seen == ["edited"], "an unchanged box was sent again")


func test_a_refused_override_is_shown_as_the_session_holds_it() -> void:
	var s := Helpers.stadium()
	var panel := _panel(s, [])
	panel.override_edits["lodScalePct"].text = "5"
	panel.override_edits["lodScalePct"].text_submitted.emit("5")
	check(panel.override_edits["lodScalePct"].text == "", "a refused value stayed in the box")
	s.set_track_detail("lodScalePct", "150")
	panel.refresh()
	check(panel.override_edits["lodScalePct"].text == "150", "refresh did not show the value")


func test_the_budget_line_shows_the_tracks_share_and_follows_edits() -> void:
	var s := Helpers.stadium()
	var panel := _panel(s, [])
	check(panel.budget_label.text.contains("The track may use"), "no budget line: %s" % panel.budget_label.text)
	var first: String = panel.budget_label.text
	panel.picker.select(0)
	panel.picker.item_selected.emit(0)
	check(panel.budget_label.text != first, "the line did not follow the preset")
	panel.override_edits["maxDrawCalls"].text_submitted.emit("50")
	check(panel.budget_label.text.contains("all taken by the cars"), "swallowed cap not flagged")

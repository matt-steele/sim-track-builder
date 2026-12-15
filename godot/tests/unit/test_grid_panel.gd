## Unit tests for ui/grid_panel.gd.
extends "res://tests/unit_test.gd"

const GridPanel := preload("res://ui/grid_panel.gd")
const Helpers := preload("res://tests/helpers.gd")


## A panel on the stadium.
func _panel() -> VBoxContainer:
	var panel: VBoxContainer = add(GridPanel.new())
	panel.setup(Helpers.stadium())
	return panel


func test_the_card_shows_both_groups_from_the_extension() -> void:
	var panel := _panel()
	check(panel.grid_fields.rows.has("slots") and panel.grid_fields.rows.has("poleSide"), "grid rows")
	check(panel.pit_fields.rows.has("boxes") and panel.pit_fields.rows.has("pitSide"), "pit rows")
	check(not panel.lane_note.visible, "lane note without a lane")
	check(panel.hint.text == GridPanel.HINT_TEXT, "hint")


func test_a_setting_is_an_edit_and_a_bad_one_fails() -> void:
	var panel := _panel()
	var edits := [0]
	var errors: Array[String] = []
	panel.edited.connect(func() -> void: edits[0] += 1)
	panel.failed.connect(func(m: String) -> void: errors.append(m))
	check(panel.set_setting("slots", 6.0), "slots refused")
	check(edits[0] == 1, "no edit reported")
	panel.refresh()
	check(panel.session.start_view()["full_slots"] == 6, "design not applied")
	check(not panel.set_setting("columns", 9.0), "bad columns taken")
	check(errors.size() == 1, "no failure reported")


func test_a_pit_lane_shows_the_note() -> void:
	var panel := _panel()
	check(panel.session.add_pit_lane(0) == "", "pit lane")
	panel.refresh()
	check(panel.lane_note.visible, "lane note hidden")


func test_mute_wraps_the_label() -> void:
	var label: Label = add(Label.new())
	GridPanel._mute(label)
	check(label.autowrap_mode == TextServer.AUTOWRAP_WORD_SMART, "wrap")
	check(label.has_theme_color_override("font_color"), "colour")

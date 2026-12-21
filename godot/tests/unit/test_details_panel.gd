## Unit tests for ui/details_panel.gd.
extends "res://tests/unit_test.gd"

const DetailsPanel := preload("res://ui/details_panel.gd")
const Helpers := preload("res://tests/helpers.gd")


## A details panel for `s`, with lists that record its edits and refusals.
func _panel(s: TrackSession, seen: Array) -> VBoxContainer:
	var panel: VBoxContainer = add(DetailsPanel.new())
	panel.setup(s)
	panel.edited.connect(func() -> void: seen.append("edited"))
	panel.failed.connect(func(m: String) -> void: seen.append(m))
	return panel


func test_build_makes_one_control_per_field_from_the_extension() -> void:
	var panel := _panel(Helpers.stadium(), [])
	var fields: Array = Helpers.stadium().track_details()
	check(panel.inputs.size() == fields.size() and fields.size() == 7, "one input per field")
	for field: Dictionary in fields:
		var input: Control = panel.inputs[field["name"]]
		check(input.placeholder_text == field["hint"], "hint of %s" % field["name"])
		check(input is TextEdit == field["multiline"], "kind of %s" % field["name"])
	check(panel.inputs["description"] is TextEdit and panel.inputs["city"] is LineEdit, "description is the long one")


func test_commit_sends_changed_text_and_skips_unchanged() -> void:
	var seen := []
	var s := Helpers.stadium()
	var panel := _panel(s, seen)
	check(not panel.commit("city"), "empty untouched field sent")
	panel.inputs["city"].text = "Scarperia"
	check(panel.commit("city") and seen == ["edited"], "change not sent: %s" % [seen])
	check(not panel.commit("city"), "same text sent twice")
	check(s.track_details()[2]["value"] == "Scarperia", "session does not hold the city")


func test_clearing_a_field_is_sent_too() -> void:
	var s := Helpers.stadium()
	var panel := _panel(s, [])
	panel.inputs["author"].text = "Me"
	panel.commit("author")
	panel.inputs["author"].text = ""
	check(panel.commit("author"), "clear not sent")
	check(s.track_details()[5]["value"] == "", "author not cleared")


func test_a_refused_text_is_reported_and_shown_back_on_refresh() -> void:
	var seen := []
	var s := Helpers.stadium()
	var panel := _panel(s, seen)
	panel.inputs["version"].text = "v".repeat(900)
	check(not panel.commit("version"), "too long text taken")
	check(seen.size() == 1 and seen[0] is String and seen[0].contains("Version"), "no reason: %s" % [seen])
	panel.refresh()
	check(panel.text_of("version") == "", "not put back")


func test_refresh_shows_session_values_after_undo() -> void:
	var s := Helpers.stadium()
	var panel := _panel(s, [])
	panel.inputs["tags"].text = "circuit, hilly"
	panel.commit("tags")
	s.undo()
	panel.refresh()
	check(panel.text_of("tags") == "", "undo not shown")
	check(panel.commit("tags") == false, "refreshed text counts as sent")


func test_a_field_with_focus_keeps_what_is_typed() -> void:
	var panel := _panel(Helpers.stadium(), [])
	var input: LineEdit = panel.inputs["city"]
	input.grab_focus()
	input.text = "Rom"
	panel.refresh()
	check(not input.has_focus() or input.text == "Rom", "typing overwritten")


func test_the_boundary_wall_switch_starts_on_and_sends_its_change() -> void:
	var seen := []
	var s := Helpers.stadium()
	var panel := _panel(s, seen)
	check(panel.boundary_check.button_pressed and s.boundary_wall(), "boundary wall not on at first")
	panel.boundary_check.button_pressed = false
	check(not s.boundary_wall() and seen == ["edited"], "switch not sent: %s" % [seen])
	s.undo()
	panel.refresh()
	check(panel.boundary_check.button_pressed, "refresh did not show the undone switch")


func test_the_biome_picker_starts_on_auto_and_lists_the_extensions_biomes() -> void:
	var s := Helpers.stadium()
	var panel := _panel(s, [])
	check(panel.biome_picker.item_count == s.biomes().size() + 1, "Auto plus one per biome")
	check(panel.biome_at(panel.biome_picker.selected) == "", "not on Auto")
	check(panel.biome_picker.get_item_text(1) == "Arid", "label not capitalised")
	check(panel.biome_note.text == s.biome_note(), "note not shown")


func test_picking_a_biome_sends_it_and_refresh_shows_an_undo() -> void:
	var seen := []
	var s := Helpers.stadium()
	var panel := _panel(s, seen)
	panel.biome_picker.select(1)
	panel.biome_picker.item_selected.emit(1)
	check(s.biome() == "arid" and seen == ["edited"], "pick not sent: %s" % [seen])
	s.undo()
	panel.refresh()
	check(panel.biome_at(panel.biome_picker.selected) == "", "refresh did not show the undo")

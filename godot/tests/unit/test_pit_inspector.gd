## Unit tests for ui/pit_inspector.gd.
extends "res://tests/unit_test.gd"

const PitPanel := preload("res://ui/pit_panel.gd")
const PitInspector := preload("res://ui/pit_inspector.gd")
const Helpers := preload("res://tests/helpers.gd")


## An inspector and its pit panel on a stadium with a pit lane.
func _inspector() -> VBoxContainer:
	var s := Helpers.stadium()
	s.add_pit_lane(0)
	var panel: VBoxContainer = add(PitPanel.new())
	panel.setup(s)
	var inspector: VBoxContainer = add(PitInspector.new())
	inspector.pit_panel = panel
	inspector.setup(s)
	return inspector


## The first blend point's handle id, adding one on the entry blend.
func _blend_point(inspector: VBoxContainer) -> String:
	var at := {}
	for handle: Dictionary in inspector.session.pit_handles():
		at[handle["id"]] = handle["at"]
	var point: Vector2 = at["entry"].lerp(at["body"], 0.3)
	return inspector.session.add_blend_point_at(point)["id"]


func test_hidden_without_a_selection() -> void:
	var inspector := _inspector()
	check(inspector.mode() == PitInspector.Mode.NONE and not inspector.visible, "shown")
	check(inspector.fields.get_child_count() == 0, "fields left")


func test_element_mode_edits_the_body_element() -> void:
	var inspector := _inspector()
	inspector.pit_panel.select_element(0)
	inspector.refresh()
	check(inspector.visible and inspector.mode() == PitInspector.Mode.ELEMENT, "mode")
	check(inspector.kind.visible and inspector.remove_button.visible and not inspector.reset_button.visible, "controls")
	check(inspector.remove_button.disabled, "can remove the only element")
	check(inspector.title.text == (PitInspector.ELEMENT_TITLE % 1).to_upper(), "title")
	check(inspector.fields.rows.has("lengthM"), "fields")
	check(inspector.set_value("lengthM", 150.0), "set field")
	var corner := TrackSession.kind_names().find("corner")
	check(inspector.change_kind(corner) and inspector.session.pit_element_kinds()[0] == "corner", "change kind")
	inspector.session.insert_pit_element("straight", 1)
	inspector.refresh()
	check(not inspector.remove_button.disabled, "cannot remove one of two elements")
	check(inspector.remove_selected() and inspector.session.pit_element_kinds().size() == 1, "remove")


func test_an_area_handle_shows_its_merge_settings_including_the_offset() -> void:
	# Selecting where the entry road meets the pit area shows the entry's settings.
	var inspector := _inspector()
	inspector.pit_panel.select_handle("entry_area")
	inspector.refresh()
	check(inspector.mode() == PitInspector.Mode.MERGE and inspector.selected_end() == "entry", "mode")
	check(inspector.title.text == "PIT ENTRY", "title")
	var names: Array = inspector.session.pit_settings("entry").map(func(f: Dictionary) -> String: return f["name"])
	check(names.has("/entry/areaOffsetM"), "offset field")
	check(not inspector.remove_button.visible, "nothing to remove")


func test_merge_mode_shows_settings_and_resets() -> void:
	var inspector := _inspector()
	inspector.pit_panel.select_handle("exit")
	inspector.refresh()
	check(inspector.mode() == PitInspector.Mode.MERGE and inspector.selected_end() == "exit", "mode")
	check(inspector.reset_button.visible and not inspector.remove_button.visible and not inspector.kind.visible, "controls")
	check(inspector.title.text == "PIT EXIT" and inspector.hint.text.ends_with(PitInspector.MERGE_HINT), "title or hint")
	check(inspector.hint.text.begins_with("Joins element"), "place")
	check(inspector.fields.rows.size() == inspector.session.pit_settings("exit").size(), "fields")
	var taper: Dictionary = inspector.session.pit_settings("exit").filter(func(f: Dictionary) -> bool: return f["type"] == "slider")[0]
	check(inspector.set_value(taper["name"], taper["min"]), "set setting")
	check(inspector.reset_curve(), "reset")


func test_merge_hint_names_the_place_or_falls_back() -> void:
	var inspector := _inspector()
	check(inspector.merge_hint("entry").begins_with("Joins element"), "place first")
	check(inspector.merge_hint("middle") == PitInspector.MERGE_HINT, "unknown end")


func test_blend_mode_removes_or_resets_its_curve() -> void:
	var inspector := _inspector()
	var id := _blend_point(inspector)
	inspector.pit_panel.select_handle(id)
	inspector.refresh()
	check(inspector.mode() == PitInspector.Mode.BLEND and inspector.selected_end() == "entry", "mode")
	check(inspector.remove_button.visible and inspector.remove_button.text == "Remove point", "remove button")
	check(not inspector.remove_button.disabled, "remove disabled")
	check(inspector.reset_curve() and not inspector.pit_panel.has_selection(), "reset kept the selection")
	inspector.pit_panel.select_handle(_blend_point(inspector))
	check(inspector.remove_selected(), "remove")


func test_body_mode_shows_a_hint() -> void:
	var inspector := _inspector()
	inspector.pit_panel.select_handle("body")
	inspector.refresh()
	check(inspector.mode() == PitInspector.Mode.BODY and inspector.hint.text == PitInspector.BODY_HINT, "body")
	check(not inspector.remove_button.visible and not inspector.reset_button.visible, "buttons")
	check(inspector.fields.get_child_count() == 0, "fields")

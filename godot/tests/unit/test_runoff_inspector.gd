## Unit tests for ui/runoff_inspector.gd.
extends "res://tests/unit_test.gd"

const RunoffPanel := preload("res://ui/runoff_panel.gd")
const RunoffInspector := preload("res://ui/runoff_inspector.gd")
const Helpers := preload("res://tests/helpers.gd")


## An inspector and its panel on the stadium with gravel trap `a1`.
func _inspector() -> VBoxContainer:
	var session := Helpers.stadium()
	Helpers.add_area(session)
	var panel: VBoxContainer = add(RunoffPanel.new())
	panel.setup(session)
	var inspector: VBoxContainer = add(RunoffInspector.new())
	inspector.runoff_panel = panel
	inspector.setup(session)
	return inspector


func test_mode_follows_the_selection() -> void:
	var inspector := _inspector()
	check(inspector.mode() == inspector.Mode.NONE, "none")
	inspector.runoff_panel.select_area("a1")
	check(inspector.mode() == inspector.Mode.AREA, "area")
	inspector.runoff_panel.select_handle("a1/0")
	check(inspector.mode() == inspector.Mode.POINT, "point")
	inspector.runoff_panel.select_handle("a1/end")
	check(inspector.mode() == inspector.Mode.ANCHOR, "anchor")
	inspector.refresh()
	check(inspector.visible and not inspector.remove_button.visible, "anchor card")
	inspector.runoff_panel.clear_selection()
	inspector.refresh()
	check(not inspector.visible, "hidden")


func test_an_area_shows_its_name_surface_and_remove() -> void:
	var inspector := _inspector()
	inspector.runoff_panel.select_area("a1")
	inspector.refresh()
	check(inspector.title.text == "GRAVEL TRAP 1", inspector.title.text)
	check(inspector.name_edit.visible and inspector.name_edit.text == "Gravel trap 1", "name")
	check(inspector.fields.rows.has("surface"), "surface field")
	check(inspector.remove_button.text == "Remove area", "remove")
	check(inspector.rename("Turn 1 trap"), "rename")
	check(inspector.set_value("surface", "sand"), "surface")
	inspector.refresh()
	check(inspector.title.text == "TURN 1 TRAP" and not inspector.error_label.visible, "after edits")


func test_a_broken_area_says_why() -> void:
	var inspector := _inspector()
	inspector.session.set_field(0, "lengthM", 5.0)
	inspector.runoff_panel.select_area("a1")
	inspector.refresh()
	check(inspector.error_label.visible, "no reason shown")


func test_a_point_shows_where_it_is_and_its_heights() -> void:
	var inspector := _inspector()
	inspector.runoff_panel.select_handle("a1/0")
	inspector.refresh()
	check(inspector.title.text == "GRAVEL TRAP 1, POINT 1", inspector.title.text)
	check(inspector.fields.rows.has("heightOffsetM") and inspector.fields.rows.has("offsetM"), "fields")
	check(inspector.final_height.visible and inspector.reset_button.visible, "point controls")
	check(inspector.set_value("heightOffsetM", 1.5), "raise")
	inspector.refresh()
	check(inspector.final_height.text == "Final height: 1.50 m", inspector.final_height.text)
	check(inspector.reset_height(), "reset")
	var info: Dictionary = inspector.session.runoff_handle_info("a1/0")
	check_near(info["height_offset_m"], 0.0, "reset to default")


func test_an_anchor_and_a_missing_handle() -> void:
	var inspector := _inspector()
	inspector.runoff_panel.select_handle("a1/start")
	inspector.refresh()
	check(inspector.title.text == "GRAVEL TRAP 1, START", inspector.title.text)
	check(inspector.facts.get_child_count() == 6, "three facts")
	inspector._show_handle({})
	check(inspector.fields.rows.is_empty(), "cleared")


func test_facts_and_metres() -> void:
	var info := {"element": "Corner 2", "side": "left", "along_m": 120.4, "kind": "point",
		"out_m": 12.0, "bank_deg": 3.0, "default_height_m": 1.0, "height_m": 1.0}
	var rows: Array = RunoffInspector.handle_facts(info)
	check(rows.size() == 5 and rows[0][1] == "Corner 2, left", "point facts")
	info["kind"] = "anchor"
	check(RunoffInspector.handle_facts(info).size() == 3, "anchor facts")
	check(RunoffInspector.metres(2.25) == "2.2 m" or RunoffInspector.metres(2.25) == "2.3 m", "metres")

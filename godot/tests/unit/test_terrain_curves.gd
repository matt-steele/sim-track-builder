## Unit tests for ui/terrain_curves.gd.
extends "res://tests/unit_test.gd"

const TerrainCurves := preload("res://ui/terrain_curves.gd")
const PanelScript := preload("res://ui/panel.gd")
const Helpers := preload("res://tests/helpers.gd")


## A section on the stadium, with drawing on and the outcomes of its edits collected.
func _section(errors: Array[String]) -> VBoxContainer:
	var section: VBoxContainer = add(TerrainCurves.new())
	section.build(Helpers.stadium(), Callable(PanelScript, "heading"))
	section.edit_done.connect(func(e: String) -> void: errors.append(e))
	section.refresh(true)
	section.draw_button.button_pressed = true
	return section


## Draws a curve from map (0, -100) to (100, -100); returns its id.
func _draw(section: VBoxContainer) -> String:
	check(section.tap(Vector2(0, -100)) and section.tap(Vector2(100, -100)), "taps refused")
	return section.drawing_curve


func test_taps_start_a_curve_then_extend_it() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	check(section.drawing(), "not drawing")
	var id := _draw(section)
	var curve: Dictionary = section.session.land_curves()[0]
	check(curve["id"] == id and curve["points"].size() == 2, "curve")
	check(section.selected_curve == id and section.selected_index == 1, "last point not selected")
	check(errors == ["", ""], "outcomes: %s" % [errors])
	check(not section.tap(Vector2(100.2, -100)), "a point too close was accepted")
	# Finishing starts the next curve afresh.
	section.set_drawing(false)
	check(not section.drawing() and section.drawing_curve == "", "still drawing")
	section.set_drawing(true)
	check(section.tap(Vector2(0, 200)) and section.session.land_curves().size() == 2, "second curve")


func test_a_curve_removed_while_drawing_is_started_afresh() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	var id := _draw(section)
	section.session.remove_land_curve(id)
	check(section.tap(Vector2(0, 50)), "tap after removal refused")
	check(section.drawing_curve != "" and section.session.land_curves().size() == 1, "not restarted")


func test_a_refused_start_draws_nothing() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	check(not section.tap(Vector2(1e9, 0)), "far start accepted")
	check(section.drawing_curve == "" and errors[0] != "", "refusal")


func test_line_inserts_moves_and_removal() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	var id := _draw(section)
	check(section.insert_on_line(id, 1, Vector2(50, -105)), "insert")
	check(section.selected_index == 1, "inserted point not selected")
	check(section.move_point(id, 1, Vector2(50, -120)), "move")
	check(section.session.land_curves()[0]["points"][1] == Vector2(50, -120), "not moved")
	check(not section.insert_on_line(id, 9, Vector2(0, 0)), "past the end accepted")
	check(section.has_selection() and section.remove_selected(), "remove point")
	check(section.session.land_curves()[0]["points"].size() == 2, "point not removed")
	check(not section.has_selection(), "selection kept")
	section.select(id, TerrainCurves.NO_POINT)
	check(section.remove_selected() and section.session.land_curves().is_empty(), "remove curve")


func test_a_lone_point_removes_its_curve() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	check(section.tap(Vector2(0, -100)), "start")
	check(section.remove_selected() and section.session.land_curves().is_empty(), "curve kept")


func test_refresh_lists_curves_and_drops_vanished_selections() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	var id := _draw(section)
	section.refresh(true)
	check(section.draw_button.text == TerrainCurves.DRAWING_TEXT, "drawing text")
	var row: Button = section.curve_list.get_child(0)
	check(row.button_pressed and row.text == "Curve 1 · 2 points · +5.0 to +5.0 m", "row: " + row.text)
	section.clear_selection()
	row.pressed.emit()
	check(section.selected_curve == id and section.selected_index == TerrainCurves.NO_POINT, "row did not select")
	check(section.selected_view([]).is_empty(), "selected view of nothing")
	section.select(id, 7)
	section.refresh(true)
	check(not section.has_selection(), "kept a point past the end")
	section.refresh(false)
	check(not section.drawing() and section.draw_button.disabled, "drawing kept without editing")


func test_row_text_spans_the_heights() -> void:
	var curve := {"number": 3, "heights": PackedFloat64Array([2.0, -1.5, 6.0])}
	check(TerrainCurves.row_text(curve) == "Curve 3 · 3 points · -1.5 to +6.0 m", TerrainCurves.row_text(curve))


func test_point_count_of_an_unknown_curve_is_zero() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	check(section._point_count("c9") == 0, "count")
	check(section._report("") and not section._report("no"), "report")

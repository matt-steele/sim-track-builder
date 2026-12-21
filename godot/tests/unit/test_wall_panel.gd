## Unit tests for ui/wall_panel.gd.
extends "res://tests/unit_test.gd"

const WallPanel := preload("res://ui/wall_panel.gd")
const Helpers := preload("res://tests/helpers.gd")


## A panel on the stadium, adding on, with one wall added (selected) when `with_wall`.
func _panel(with_wall := true) -> VBoxContainer:
	var panel: VBoxContainer = add(WallPanel.new())
	panel.setup(Helpers.stadium())
	panel.set_editing(true)
	panel.refresh()
	check(Helpers.press(panel.add_button, true), "panel.add_button is enabled")
	if with_wall:
		var centre: PackedVector2Array = panel.session.edge(0)
		check(panel.tapped(centre[2]), "first tap refused")
		check(panel.tapped(centre[10]), "wall not added")
	return panel


func test_a_plain_track_shows_no_walls() -> void:
	var panel := _panel(false)
	check(panel.state_label.text == WallPanel.NONE_TEXT, "summary")
	check(panel.wall_list.get_child_count() == 0, "list")
	check(panel.kind_picker.item_count == TrackSession.wall_kind_names().size(), "kinds")
	check(panel.chosen_kind() == "concrete", "default kind")


func test_adding_takes_two_clicks_and_says_which() -> void:
	var panel := _panel(false)
	panel.refresh()
	check(panel.adding() and panel.add_button.text == WallPanel.FIRST_TEXT, "first prompt")
	check(panel.tapped(Vector2(1, 1)) and panel.has_first_point, "first click")
	panel.refresh()
	check(panel.add_button.text == WallPanel.SECOND_TEXT, "second prompt")
	# Toggling add off forgets the half-placed wall.
	panel.refresh()
	check(Helpers.press(panel.add_button, false), "panel.add_button is enabled")
	check(not panel.has_first_point, "first point kept")
	panel.refresh()
	check(panel.add_button.text == WallPanel.ADD_TEXT, "idle text")


func test_adding_selects_lists_and_ends_adding() -> void:
	var panel := _panel()
	check(panel.selected_wall != "" and not panel.adding(), "not selected or still adding")
	panel.refresh()
	check(panel.state_label.text == WallPanel.COUNT_TEXT % 1, "summary")
	var row: Button = panel.wall_list.get_child(0)
	check(row.button_pressed and row.text.begins_with("1 · Concrete wall"), "row: " + row.text)


func test_a_refused_wall_reports_why() -> void:
	var panel := _panel(false)
	var errors: Array[String] = []
	panel.failed.connect(func(m: String) -> void: errors.append(m))
	panel.kind_picker.select(0)
	panel.tapped(Vector2(1, 1))
	check(not panel.tapped(Vector2(1, 1)) and errors.size() == 1, "a zero-length wall was accepted")


func test_list_moves_and_removes_edit() -> void:
	var panel := _panel()
	var id: String = panel.selected_wall
	panel.clear_selection()
	panel.refresh()
	(panel.wall_list.get_child(0) as Button).pressed.emit()
	check(panel.selected_wall == id, "list did not select")
	var before: float = panel.selected_view(panel.session.walls())["length"]
	check(panel.move_handle(id + "/end", panel.session.edge(0)[20]), "move refused")
	check(panel.selected_view(panel.session.walls())["length"] > before, "end did not move")
	check(panel.remove_selected() and panel.session.walls().is_empty(), "remove")
	check(panel.selected_view([]).is_empty(), "selected view")


func test_turning_editing_off_clears_and_rows_name_broken_walls() -> void:
	var panel := _panel()
	panel.set_editing(false)
	check(panel.selected_wall == "" and not panel.adding(), "not cleared")
	var broken := {"number": 2, "label": "Metal barrier", "error": "too far", "side": "left", "length": 0.0}
	check(WallPanel.row_text(broken) == WallPanel.BROKEN_ROW_TEXT % [2, "Metal barrier"], "broken row")


func test_the_gap_snaps_unless_shift_frees_it() -> void:
	# Two clicks 10 m beyond the road's left edge: snapped, then (Shift) kept as clicked.
	var panel := _panel(false)
	var edge: PackedVector2Array = panel.session.edge(0)
	var out := Vector2(0, -10)
	check(panel.tapped(edge[2] + out, false) and panel.tapped(edge[10] + out, false), "snapped wall")
	panel.refresh()
	check(Helpers.press(panel.add_button, true), "panel.add_button is enabled")
	check(panel.tapped(edge[2] + out, true) and panel.tapped(edge[10] + out, true), "free wall")
	var walls: Array = panel.session.walls()
	check(walls.size() == 2, "walls: %d" % walls.size())
	check(walls[1]["offset"] > walls[0]["offset"] + 1.0, "offsets %s %s" % [walls[0]["offset"], walls[1]["offset"]])


## A panel with one wall about 40 m long, selected, long enough to hold curve points.
func _long_wall_panel() -> VBoxContainer:
	var panel := _panel(false)
	var centre: PackedVector2Array = panel.session.edge(0)
	panel.refresh()
	check(Helpers.press(panel.add_button, true), "panel.add_button is enabled")
	check(panel.tapped(centre[2]) and panel.tapped(centre[40]), "long wall not added")
	return panel


func test_a_curve_point_is_added_by_a_click_on_the_wall_and_removed_by_handle() -> void:
	var panel := _long_wall_panel()
	var wall: Dictionary = panel.session.walls()[0]
	check(not panel.adding_point(), "adding a point before the button")
	panel.refresh()
	check(Helpers.press(panel.point_button, true), "panel.point_button is enabled")
	check(panel.adding_point(), "button does not start adding")
	var line: PackedVector2Array = wall["points"]
	check(panel.point_tapped(line[line.size() / 2]), "point refused (length %s)" % wall["length"])
	check(not panel.adding_point(), "still adding after the click")
	var points: Array = panel.session.walls()[0]["curve_points"]
	check(points.size() == 1, "points: %d" % points.size())
	check(panel.remove_point(wall["id"] + "/p0"), "point not removed")
	check(panel.session.walls()[0]["curve_points"].is_empty(), "point still there")
	check(not panel.remove_point(wall["id"] + "/start"), "an end handle removed")


func test_a_point_click_off_the_wall_reports_why_and_turning_editing_off_stops_adding() -> void:
	var panel := _long_wall_panel()
	panel.refresh()
	check(Helpers.press(panel.point_button, true), "panel.point_button is enabled")
	check(not panel.point_tapped(Vector2(-5000, -5000)), "a far click added a point")
	panel.refresh()
	check(Helpers.press(panel.point_button, true), "panel.point_button is enabled")
	panel.set_editing(false)
	check(not panel.adding_point(), "adding survives editing off")


## A panel on the stadium with drawing on, nothing drawn yet.
func _draw_panel() -> VBoxContainer:
	var panel := _panel(false)
	panel.refresh()
	check(Helpers.press(panel.add_button, false), "panel.add_button is enabled")
	panel.refresh()
	check(Helpers.press(panel.draw_button, true), "panel.draw_button is enabled")
	return panel


func test_drawing_takes_a_click_per_point_and_finish_adds_the_wall() -> void:
	var panel := _draw_panel()
	check(panel.drawing() and not panel.adding(), "drawing mode")
	panel.refresh()
	check(panel.finish_button.disabled, "finish enabled with no points")
	check(panel.tapped(Vector2(500, 500)) and panel.tapped(Vector2(530, 500)), "points refused")
	panel.refresh()
	check(panel.draw_button.text == WallPanel.DRAW_PICK_TEXT % 2, "prompt: " + panel.draw_button.text)
	check(not panel.finish_button.disabled, "finish disabled with two points")
	check(panel.finish_drawing(), "wall not added")
	var wall: Dictionary = panel.session.walls()[0]
	check(wall["free"] and panel.selected_wall == wall["id"], "not a selected map wall")
	check(not panel.drawing() and panel.draft.is_empty(), "drawing continues")
	panel.refresh()
	var row: Button = panel.wall_list.get_child(0)
	check(row.text.begins_with("1 · Concrete wall · on the map"), "row: " + row.text)


func test_a_bad_line_is_reported_and_kept_and_the_modes_exclude_each_other() -> void:
	var panel := _draw_panel()
	var errors: Array[String] = []
	panel.failed.connect(func(m: String) -> void: errors.append(m))
	panel.tapped(Vector2(500, 500))
	check(not panel.finish_drawing() and errors.size() == 1, "one point accepted")
	check(panel.draft.size() == 1, "draft lost")
	# Turning on the other way to add forgets the drawing; turning editing off does too.
	panel.refresh()
	check(Helpers.press(panel.add_button, true), "panel.add_button is enabled")
	check(not panel.draw_button.button_pressed and panel.draft.is_empty(), "modes overlap")
	panel.refresh()
	check(Helpers.press(panel.draw_button, true), "panel.draw_button is enabled")
	panel.set_editing(false)
	check(not panel.drawing(), "drawing survives editing off")

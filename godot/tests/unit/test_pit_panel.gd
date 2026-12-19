## Unit tests for ui/pit_panel.gd.
extends "res://tests/unit_test.gd"

const PitPanel := preload("res://ui/pit_panel.gd")
const Helpers := preload("res://tests/helpers.gd")


## The panel on a stadium, with a pit lane when `with_lane`.
func _panel(with_lane := true) -> VBoxContainer:
	var s := Helpers.stadium()
	if with_lane:
		s.add_pit_lane(0)
	var panel: VBoxContainer = add(PitPanel.new())
	panel.setup(s)
	return panel


## The position of the panel session's handle `id`.
func _at(panel: VBoxContainer, id: String) -> Vector2:
	for handle: Dictionary in panel.session.pit_handles():
		if handle["id"] == id:
			return handle["at"]
	return Vector2.INF


func test_without_a_lane_only_the_add_button_shows() -> void:
	var panel := _panel(false)
	check(panel.add_lane_button.visible and not panel.summary.visible, "add button or summary")
	check(panel._lane_controls.all(func(c: Control) -> bool: return not c.visible), "lane controls shown")
	check(panel.hint.text == PitPanel.NO_LANE_TEXT, "hint")
	check(panel.add_menu.get_popup().item_count == TrackSession.kind_names().size(), "kinds")


func test_add_and_remove_the_lane() -> void:
	var panel := _panel(false)
	panel.session.select(1)
	check(panel.add_lane(), "add")
	panel.refresh()
	check(not panel.add_lane_button.visible and panel.list.item_count == 1, "lane not shown")
	check(panel.summary.text.ends_with("boxes fit"), "summary: " + panel.summary.text)
	check(panel.lane_fields.rows.size() > 0, "lane settings")
	check(not panel.add_lane(), "added a second lane")
	panel.select_element(0)
	check(panel.remove_lane() and not panel.has_selection(), "remove")


func test_editing_and_adding() -> void:
	var panel := _panel()
	var changes := [0]
	panel.selection_changed.connect(func() -> void: changes[0] += 1)
	panel.set_editing(true)
	panel.refresh()
	check(Helpers.press(panel.blend_button, true), "panel.blend_button is enabled")
	panel.refresh()
	check(panel.editing() and panel.adding() and panel.blend_button.text == PitPanel.ADDING_BLEND_TEXT, "adding")
	panel.select_handle("entry")
	panel.set_editing(false)
	check(not panel.adding() and panel.selected_handle == "", "editing off kept state")
	check(changes[0] == 4, "selection changes: %d" % changes[0])


func test_selection_replaces_the_element_selection() -> void:
	var panel := _panel()
	panel.session.select(2)
	panel.select_handle("exit")
	check(panel.session.selected() == -1 and panel.has_selection(), "element kept")
	panel.select_element(0)
	check(panel.selected_handle == "" and panel.selected_element == 0, "handle kept")
	panel.clear_selection()
	check(not panel.has_selection(), "cleared")


func test_blend_end_and_summary_text() -> void:
	check(PitPanel.blend_end("entry/n1") == "entry" and PitPanel.blend_end("exit") == "", "blend end")
	check(PitPanel.summary_text({}) == "", "empty")
	check(PitPanel.summary_text({"error": "bad"}) == PitPanel.NO_BUILD_TEXT % "bad", "error")
	var view := {"error": "", "boxes": PackedVector2Array([Vector2.ZERO, Vector2.ONE]), "boxes_wanted": 3}
	check(PitPanel.summary_text(view) == PitPanel.BOXES_TEXT % [2, 3], "boxes")


func test_move_handles_and_failures() -> void:
	var panel := _panel()
	check(panel.move_handle("exit", _at(panel, "exit") + Vector2(0, 2)), "move exit")
	var errors: Array = []
	panel.failed.connect(func(message: String) -> void: errors.append(message))
	check(not panel.move_handle("nope", Vector2.ZERO) and errors.size() == 1, "missing handle moved")


func test_add_and_remove_blend_points() -> void:
	var panel := _panel()
	panel.set_editing(true)
	panel.refresh()
	check(Helpers.press(panel.blend_button, true), "panel.blend_button is enabled")
	panel.session.select(1)
	var entry := _at(panel, "entry")
	var body := _at(panel, "body")
	check(panel.add_blend_point(entry.lerp(body, 0.3)), "add")
	check(PitPanel.blend_end(panel.selected_handle) == "entry" and not panel.adding(), "selection or still adding")
	check(panel.session.selected() == -1, "element selection kept")
	check(panel.can_remove_selected() and panel.remove_selected() and panel.selected_handle == "", "remove")
	check(not panel.add_blend_point(Vector2(1e5, 1e5)), "added far from the blends")


func test_body_elements() -> void:
	var panel := _panel()
	check(panel.add_element(1) and panel.selected_element == 1, "append")
	panel.select_element(0)
	check(panel.add_element(0) and panel.selected_element == 1, "insert after selection")
	panel.refresh()
	check(panel.list.item_count == 3 and panel.list.is_selected(1), "list")
	check(panel.can_remove_selected() and panel.remove_selected(), "remove element")
	check(panel.selected_element == -1 and not panel.can_remove_selected(), "selection kept")
	panel.select_handle("entry")
	check(not panel.can_remove_selected() and not panel.remove_selected(), "removed a merge")


func test_set_setting() -> void:
	var panel := _panel()
	var field: Dictionary = panel.session.pit_settings("lane").filter(func(f: Dictionary) -> bool: return f["type"] == "slider")[0]
	check(panel.set_setting(field["name"], field["min"]), "set")
	check(not panel.set_setting("/nope", 1.0), "set a missing setting")


func test_refresh_drops_a_selection_that_is_gone_and_shows_warnings() -> void:
	var panel := _panel()
	panel.selected_handle = "entry/gone"
	panel.selected_element = 9
	panel.refresh()
	check(not panel.has_selection(), "kept a missing selection")
	var side: String = panel.session.pit_settings("exit")[0]["value"]
	panel.session.set_pit_setting("/exit/at/side", "left" if side == "right" else "right")
	panel.refresh()
	check(panel.warnings.visible and panel.warnings.text != "", "no warning for a crossing")


func test_the_edit_switch_stays_hidden_when_the_shell_owns_editing() -> void:
	var panel := _panel(false)
	panel.session.select(1)
	panel.add_lane()
	panel.refresh()
	check(panel.edit_toggle.visible, "switch hidden in a plain panel")
	panel.shows_edit_switch = false
	panel.refresh()
	check(not panel.edit_toggle.visible, "switch shown under the shell")

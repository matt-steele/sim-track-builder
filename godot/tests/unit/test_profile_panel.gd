## Unit tests for ui/profile_panel.gd.
extends "res://tests/unit_test.gd"

const ProfilePanel := preload("res://ui/profile_panel.gd")
const Helpers := preload("res://tests/helpers.gd")
## How far past the road a click still lands in these tests, metres.
const GRACE_M := 1.0


## A panel on the stadium, with one slice added on the first straight (selected) when `with_slice`.
func _panel(with_slice := true) -> VBoxContainer:
	var panel: VBoxContainer = add(ProfilePanel.new())
	panel.setup(Helpers.stadium())
	if with_slice:
		check(panel.add_slice(road_point(panel.session, 20), GRACE_M), "slice not added")
	return panel


## A map point on the stadium's centreline, the `index`-th centre sample.
static func road_point(session: TrackSession, index: int) -> Vector2:
	return session.edge(TrackSession.EDGE_CENTRE)[index]


func test_a_plain_track_shows_the_default_and_no_slices() -> void:
	var panel := _panel(false)
	check(panel.state_label.text == ProfilePanel.NONE_TEXT, "summary")
	check(panel.table.row_button("v1") == null, "list")
	check(panel.default_option.selected == 0, "default not flat")
	check(panel.add_button.disabled, "add enabled without editing")


func test_editing_enables_adding_and_turning_off_clears() -> void:
	var panel := _panel()
	panel.set_editing(true)
	panel.refresh()
	check(panel.editing() and not panel.add_button.disabled, "editing")
	panel.add_button.button_pressed = true
	check(panel.adding(), "adding")
	panel.refresh()
	check(panel.add_button.text == ProfilePanel.ADDING_TEXT, "adding text")
	panel.set_editing(false)
	check(not panel.adding() and panel.selected_slice == "", "not cleared")


func test_adding_selects_and_lists_the_slice() -> void:
	var panel := _panel()
	check(panel.selected_slice != "", "not selected")
	panel.refresh()
	check(panel.state_label.text == ProfilePanel.COUNT_TEXT % 1, "summary")
	var row: Button = panel.table.row_button(panel.selected_slice)
	check(row.button_pressed and row.text.begins_with("1 · Flat"), "row: " + row.text)
	var errors: Array[String] = []
	panel.failed.connect(func(m: String) -> void: errors.append(m))
	check(not panel.add_slice(Vector2(5000, 5000), GRACE_M) and errors.is_empty(), "plain miss spoke")
	panel.set_editing(true)
	panel.add_button.button_pressed = true
	check(not panel.add_slice(Vector2(5000, 5000), GRACE_M) and errors == [ProfilePanel.MISS_TEXT], "armed miss silent")


func test_list_buttons_select_and_moves_and_removes_edit() -> void:
	var panel := _panel()
	var id: String = panel.selected_slice
	panel.clear_selection()
	panel.refresh()
	panel.table.row_button(id).pressed.emit()
	check(panel.selected_slice == id, "list did not select")
	var before: float = panel.selected_view(panel.session.profile_slices())["s"]
	check(panel.move_slice(id, road_point(panel.session, 40)), "move refused")
	check(panel.selected_view(panel.session.profile_slices())["s"] > before, "did not move")
	check(panel.remove_selected() and panel.session.profile_slices().is_empty(), "remove")
	check(panel.selected_view([]).is_empty(), "selected view")


func test_default_profile_and_names() -> void:
	var panel := _panel()
	check(panel.set_default(1), "default refused")
	panel.refresh()
	check(panel.session.default_profile() == "crowned" and panel.default_option.selected == 1, "default")
	check(ProfilePanel.slice_name({"preset": "camberLeft"}) == "Camber left", "preset name")
	check(ProfilePanel.slice_name({"preset": ""}) == ProfilePanel.EDITED_NAME, "custom name")


func test_refresh_drops_a_vanished_selection() -> void:
	var panel := _panel()
	panel.session.remove_profile_slice(panel.selected_slice)
	panel.refresh()
	check(panel.selected_slice == "", "kept a removed slice")


func test_select_slice_emits() -> void:
	var panel := _panel(false)
	var fired := [false]
	panel.selection_changed.connect(func() -> void: fired[0] = true)
	panel.select_slice("v9")
	check(fired[0] and panel.selected_slice == "v9", "select")


func test_slides_to_a_distance_and_removes_by_id() -> void:
	var panel := _panel()
	var id: String = panel.selected_slice
	check(panel.lap_length() > 100.0, "lap length")
	check(panel.move_slice_to_s(id, 120.0), "slide refused")
	check_near(panel.session.profile_slices()[0]["s"], 120.0, "slid", 1.0)
	check(not panel.move_slice_to_s(id, NAN), "bad distance accepted")
	panel.clear_selection()
	check(panel.remove_slice(id) and panel.session.profile_slices().is_empty(), "not removed")
	check(panel.lap_length() > 0.0, "lap length after")


func test_the_table_boxes_show_and_edit_each_slice_distance() -> void:
	var panel := _panel()
	var id: String = panel.selected_slice
	panel.refresh()
	var spin: SpinBox = panel.table.row_spins(id)[0]
	check_near(spin.metric_value(), panel.session.profile_slices()[0]["s"], "box shows the place", 0.5)
	spin.value = 77.0
	check_near(panel.session.profile_slices()[0]["s"], 77.0, "box slid the slice", 0.6)

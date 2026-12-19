## Unit tests for main.gd.
extends "res://tests/unit_test.gd"

const Tools := preload("res://ui/shell/tools.gd")
const PolishRequest := preload("res://ui/shell/polish_request.gd")
const ExportPresets := preload("res://ui/shell/export_presets.gd")
const EditorCommands := preload("res://ui/shell/editor_commands.gd")
const EditorTheme := preload("res://ui/editor_theme.gd")
const MainScene := preload("res://main.tscn")
const Main := preload("res://main.gd")
const Helpers := preload("res://tests/helpers.gd")
const MapArea := preload("res://ui/map_area.gd")
const Units := preload("res://ui/units.gd")


func _main() -> Control:
	return add(MainScene.instantiate())


func test_ready_connects_panels_and_view() -> void:
	var main := _main()
	check(main.panels().size() == 29, "panels")
	for panel in main.panels():
		check(panel.session == main.session, "panel without the session")
	check(main.view.session == main.session, "view without the session")
	check(main.element_list.list.item_count == 3, "list not filled")


func test_build_ui_adds_the_side_and_view() -> void:
	var main := _main()
	check(main.view.is_inside_tree() and main.status.is_inside_tree(), "missing parts")
	check(main.end_menu.item_count == TrackSession.kind_names().size(), "end menu")
	check(main.map_area.is_inside_tree() and main.view.get_parent() == main.map_area, "map area")


func test_refresh_passes_the_track_to_the_3d_preview() -> void:
	var main := _main()
	main.refresh()
	check(main.map_area.preview._session == main.session, "preview without the session")


func test_on_edited_refreshes_and_clears_errors() -> void:
	var main := _main()
	main.show_status("old", true)
	main.session.append("straight")
	main.on_edited()
	check(main.status.text == "" and not main.status.visible, "status not cleared")
	check(main.element_list.list.item_count == 4, "list not refreshed")


func test_show_error_and_status() -> void:
	var main := _main()
	main.show_error("bad")
	check(main.status.text == "bad" and main.status.visible, "error not shown")
	check(main.status.get_theme_color("font_color") == main.ERROR_COLOUR, "error colour")
	main.show_status("fine", false)
	check(main.status.get_theme_color("font_color") == Color.WHITE, "normal colour")


func test_refresh_updates_the_view() -> void:
	var main := _main()
	main.session.select(1)
	main.refresh()
	check(not main.view._sel_left.is_empty(), "view not refreshed")


func test_pick_selects_from_the_view() -> void:
	var main := _main()
	main.pick(2)
	check(main.session.selected() == 2 and main.element_panel.visible, "not selected")
	main.pick(-1)
	check(main.session.selected() == -1, "not cleared")


func test_end_menu_adds_at_either_end() -> void:
	var main := _main()
	main.show_end_menu(true)
	check(main.end_menu.visible, "menu not shown")
	main.end_menu.hide()
	check(main.add_at_end_menu(1) and main.session.kind_name(0) == "corner", "not prepended")
	main.show_end_menu(false)
	main.end_menu.hide()
	check(main.add_at_end_menu(0) and main.session.kind_name(4) == "straight", "not appended")


func test_add_at_end_menu_reports_errors() -> void:
	var main := _main()
	# Just under the 50 km limit, so a new corner (about 52 m) takes it over.
	check(main.session.set_field(0, "lengthM", 49880.0) == "", "setup")
	main.show_end_menu(false)
	main.end_menu.hide()
	check(not main.add_at_end_menu(1), "too long accepted")
	check(main.status.visible, "error not shown")


## A key event for shortcut tests.
func _key(keycode: Key, ctrl := false, shift := false) -> InputEventKey:
	var key := InputEventKey.new()
	key.pressed = true
	key.keycode = keycode
	key.ctrl_pressed = ctrl
	key.shift_pressed = shift
	return key


func test_shortcuts_undo_redo_and_delete() -> void:
	var main := _main()
	main.session.append("straight")
	check(main.handle_shortcut(_key(KEY_Z, true)), "undo")
	check(main.handle_shortcut(_key(KEY_Z, true, true)), "redo shift")
	check(main.handle_shortcut(_key(KEY_Z, true)) and main.handle_shortcut(_key(KEY_Y, true)), "redo y")
	check(not main.handle_shortcut(_key(KEY_DELETE)), "deleted with no selection")
	main.session.select(0)
	check(main.handle_shortcut(_key(KEY_DELETE)) and main.session.element_count() == 3, "delete")
	check(not main.handle_shortcut(_key(KEY_J)), "other key handled")


func test_unhandled_key_input_ignores_releases() -> void:
	var main := _main()
	main.session.append("straight")
	var release := _key(KEY_Z, true)
	release.pressed = false
	main._unhandled_key_input(release)
	check(main.session.element_count() == 4, "release handled")
	main._unhandled_key_input(_key(KEY_Z, true))
	check(main.session.element_count() == 3, "press not handled")


func test_layout_puts_tools_in_the_card_and_inspectors_in_the_floating_inspector() -> void:
	var main := _main()
	check(main.tool_card.is_ancestor_of(main.element_list) and main.tool_card.is_ancestor_of(main.layout_panel), "tools not in the card")
	check(main.inspector.is_ancestor_of(main.element_panel), "element panel not in the inspector")
	check(main.canvas.is_ancestor_of(main.tool_dock) and main.canvas.is_ancestor_of(main.status_card), "floating parts")
	check(main.theme != null, "theme not applied")


func test_inspector_shows_only_with_a_selection() -> void:
	var main := _main()
	main.session.select(-1)
	main.refresh()
	check(not main.inspector.visible, "empty state")
	main.pick(1)
	check(main.inspector.visible and main.element_panel.visible, "selected state")
	main.deselect()
	check(not main.inspector.visible, "not hidden on deselect")


func test_cards_stay_put_when_the_map_moves() -> void:
	var main := _main()
	main.pick(1)
	var before: Vector2 = main.inspector.position
	main.view.camera.offset += Vector2(120, 80)
	main.view.queue_redraw()
	main.refresh()
	check(main.inspector.position == before, "inspector moved with the map: %s" % main.inspector.position)


func test_place_cards_keeps_remembered_places_inside_the_canvas() -> void:
	var main := _main()
	main.pick(1)
	main.inspector.user_position = Vector2(100000, 100000)
	main.place_cards()
	check(main.inspector.position.x < 100000 and main.inspector.position.y < 100000, "left off the canvas")
	check(main.inspector.keep_right >= main.view_column.size.x, "view column room")


func test_tools_open_from_the_dock_and_close() -> void:
	var main := _main()
	main.tool_dock.buttons["kerbs"].pressed.emit()
	check(main.tool_card.open_id == "kerbs" and main.kerb_panel.editing(), "kerbs not open for editing")
	check(not main.kerb_panel.edit_toggle.visible, "edit switch shown")
	main.tool_card.close_button.pressed.emit()
	check(main.tool_card.open_id == "" and not main.tool_card.visible, "not closed")
	main.pick(2)
	check(main.tool_card.open_id == "", "a closed card opened on selection")


func test_selecting_never_switches_the_open_tool() -> void:
	# B-04: picking something (a road click, a kerb) leaves the open tool alone.
	var main := _main()
	main.tools.open("timing")
	main.pick(1)
	check(main.tool_card.open_id == "timing", "an element pick switched tool")
	main.pick_kerb("k1")
	check(main.tool_card.open_id == "timing", "a kerb pick switched tool")


func test_road_click_selects_only_in_the_elements_tool_or_none() -> void:
	var main := _main()
	main.pick_from_map(1)
	check(main.session.selected() == 1, "no tool: click did not select")
	main.tools.open("track")
	main.pick_from_map(2)
	check(main.session.selected() == 2 and main.tool_card.open_id == "track", "elements: click did not select")
	main.tools.open("timing")
	main.pick_from_map(1)
	check(main.session.selected() == -1 and main.tool_card.open_id == "timing", "timing: road click selected or switched")


func test_changing_tool_clears_the_selection() -> void:
	# U-36: opening, switching and closing a tool all clear what was selected.
	var main := _main()
	main.pick(1)
	main.tools.open("kerbs")
	check(main.session.selected() == -1, "open kept the selection")
	main.pick(1)
	main.tools.open("walls")
	check(main.session.selected() == -1, "switch kept the selection")
	main.pick(1)
	main.tools.close()
	check(main.session.selected() == -1 and not main.inspector.visible, "close kept the selection or inspector")
	main.line_panel.selected_point = "x"
	main.tools.open("line")
	check(main.line_panel.selected_point == "", "line point kept")


func test_tools_keep_the_view_unless_they_need_another() -> void:
	# U-35: H on the map goes to the Elevation view (never the 3D preview) and closing
	# returns to the map; a map tool opened from the Elevation view returns to the map;
	# a tool that works in the showing view leaves it alone.
	var main := _main()
	var area: VBoxContainer = main.map_area
	main.tools.open("elevation")
	check(area.current == MapArea.View.ELEVATION, "elevation tool did not show the Elevation view")
	main.tools.close()
	check(area.current == MapArea.View.MAP, "closing did not return to the map")
	main.tools.open("elevation")
	main.tools.open("kerbs")
	check(area.current == MapArea.View.MAP, "a map tool left the Elevation view showing")
	area.show_view(MapArea.View.PREVIEW)
	main.tools.open("terrain")
	check(area.current == MapArea.View.PREVIEW, "terrain changed the 3D preview it works in")
	main.tools.open("elevation")
	check(area.current == MapArea.View.PREVIEW, "elevation changed the 3D preview it works in")
	main.tools.close()
	check(area.current == MapArea.View.PREVIEW, "closing changed a view the user chose")


func test_choosing_a_view_cancels_the_return_and_is_remembered() -> void:
	var main := _main()
	main.tools.open("elevation")
	main.view_column.buttons[MapArea.View.PREVIEW].pressed.emit()
	main.tools.close()
	check(main.map_area.current == MapArea.View.PREVIEW, "closing undid the user's own choice")
	check(main.tools.views.preferred("elevation") == MapArea.View.PREVIEW, "choice not remembered")
	main.map_area.show_view(MapArea.View.MAP)
	main.tools.open("elevation")
	check(main.map_area.current == MapArea.View.PREVIEW, "preferred view not used")


func test_status_card_shows_only_with_a_message() -> void:
	var main := _main()
	main.show_status("hello", false)
	check(main.status_card.visible, "status hidden")
	main.show_status("", false)
	check(not main.status_card.visible, "status shown")


func test_line_view_follows_the_line_panel() -> void:
	var main := _main()
	main.line_panel.set_editing(true)
	main.line_panel.add_button.button_pressed = true
	main.refresh()
	check(main.view.line_editing and main.view.line_adding, "view not synced")


func test_delete_removes_a_selected_line_point_first() -> void:
	var main := _main()
	main.session = Helpers.stadium()
	for panel in main.panels():
		panel.session = main.session
	main.view.session = main.session
	var added: Dictionary = main.session.add_line_point(main.session.line_handles()[0]["at"], 4.0, "apex")
	main.line_panel.select_point(added["id"])
	main.session.select(0)
	check(main.handle_shortcut(_key(KEY_DELETE)), "delete")
	check(main.session.element_count() == 4 and not main.session.line_edited(), "removed the element, not the point")


func test_persistence_is_off_under_test_so_real_user_files_are_untouched() -> void:
	var main := _main()
	check(main.prefs == null and main.app_state == null, "state kept during a test run")


func test_a_fresh_start_forgets_the_last_file_so_save_asks() -> void:
	var main := _main()
	main.file_actions.current_path = "/x/last.stbtrack"
	main._restore_state()
	check(main.file_actions.current_path == "", "fresh track still bound to the last file")


func test_move_start_line_slides_the_line_or_reports_why_not() -> void:
	var main := _main()
	main.session = Helpers.stadium()
	main.element_panel.session = main.session
	# The middle of the stadium's first hairpin (300 m straight, then a 180 degree left).
	var corner_point := Vector2(73, -25)
	check(not main.move_start_line(corner_point), "dragged onto a corner")
	check(main.status.visible, "error not shown")
	check(main.session.start_element() == -1, "a corner was chosen")
	# On the automatic line a drag along a straight chooses that straight (U-22).
	check(main.move_start_line(main.session.edge(0)[2]), "automatic line refused")
	check(main.session.start_element() == 0, "straight not chosen")
	var before: Dictionary = main.session.start_view()
	check(main.move_start_line(Vector2(-100, 0)), "drag refused")
	check(not main.status.visible, "error left showing")
	check(main.session.start_view()["left"] != before["left"], "line did not move")


func test_elevation_card_drives_the_preview() -> void:
	# Turning editing on puts the 3D preview in elevation mode (it never switches view
	# itself; the tool does, see test_tools_keep_the_view_unless_they_need_another); Delete removes the selected point.
	var main := _main()
	main.session = Helpers.stadium()
	for panel in main.panels():
		panel.session = main.session
	var id: String = main.session.add_elevation_at(main.session.road_hit(Vector3(-152, 50, 0), Vector3.DOWN)["at"])
	main.map_area.show_view(MapArea.View.PREVIEW)
	main.elevation_panel.set_editing(true)
	check(main.map_area.preview.visible and main.map_area.preview.elevation_editing, "preview not in elevation mode")
	main.map_area.preview.elevation_picked.emit(id)
	check(main.elevation_panel.selected_point == id and main.map_area.preview.elevation_selected == id, "pick not passed on")
	var key := InputEventKey.new()
	key.keycode = KEY_DELETE
	check(main.handle_shortcut(key), "delete not handled")
	check(main.session.elevation_points().is_empty(), "point not removed")



func test_elevation_view_edits_points_and_picks_elements() -> void:
	# With the Elevation view showing, turning editing on keeps it; its picks, adds and
	# drags reach the card, and a band click selects the element.
	var main := _main()
	main.session = Helpers.stadium()
	for panel in main.panels():
		panel.session = main.session
	main.map_area.show_view(MapArea.View.ELEVATION)
	main.elevation_panel.set_editing(true)
	var view: Control = main.map_area.elevation
	check(view.visible and not main.map_area.preview.visible, "editing left the Elevation view")
	var id: String = main.session.add_elevation_at_s(100.0)
	view.point_added.emit(id)
	check(main.elevation_panel.selected_point == id and view.selected_point == id, "add not passed on")
	view.point_delete_requested.emit(id)
	check(main.session.elevation_points().is_empty() and main.elevation_panel.selected_point == "", "delete not passed on")
	id = main.session.add_elevation_at_s(100.0)
	view.point_added.emit(id)
	main.elevation_panel.fit_button.pressed.emit()
	check(view._heights_fitted and not view._heights_manual, "fit not passed on")
	main.session.set_elevation_height(id, "both", 3.0)
	view.point_edited.emit()
	check(main.elevation_panel.state_label.text != main.elevation_panel.FLAT_TEXT, "edit not refreshed")
	view.point_picked.emit("")
	check(main.elevation_panel.selected_point == "", "pick not passed on")
	view.element_picked.emit(2)
	check(main.session.selected() == 2 and view._data["selected_element"] == 2, "element not picked")

func test_road_profile_card_drives_the_map_and_inspector() -> void:
	# Editing shows bars on the map; a bar pick selects in the card and shows the inspector; Delete removes it.
	var main := _main()
	var at: Vector2 = main.session.edge(TrackSession.EDGE_CENTRE)[20]
	main.profile_panel.set_editing(true)
	check(main.view.profile_editing, "view not editing")
	main.view.profile_tapped.emit(at, 1.0)
	var id: String = main.profile_panel.selected_slice
	check(id != "" and main.profile_inspector.visible, "slice not added or inspector hidden")
	main.view.profile_slice_picked.emit(id)
	check(main.view.profile_selected == id, "pick not passed on")
	main.pick(0)
	check(main.profile_panel.selected_slice == "", "element pick kept the slice")
	main.profile_panel.select_slice(id)
	var key := InputEventKey.new()
	key.keycode = KEY_DELETE
	check(main.handle_shortcut(key), "delete not handled")
	check(main.session.profile_slices().is_empty(), "slice not removed")
	main.view.profile_tapped.emit(at, 1.0)
	main.view.profile_slice_delete_requested.emit(main.profile_panel.selected_slice)
	check(main.session.profile_slices().is_empty(), "right-click delete not passed on")


func test_drivable_areas_drive_the_view_and_delete() -> void:
	var main := _main()
	main.session = Helpers.stadium()
	for panel in main.panels():
		panel.session = main.session
	main.view.session = main.session
	Helpers.add_area(main.session)
	main.runoff_panel.set_editing(true)
	main.pick_pit_handle("entry")
	main.view.runoff_handle_picked.emit("a1/0")
	check(main.runoff_panel.selected_handle == "a1/0" and main.pit_panel.selected_handle == "", "handle pick")
	main.refresh()
	check(main.view.runoff_editing and main.view.runoff_selected == "a1/0", "view not synced")
	check(main.runoff_inspector.visible, "inspector card hidden")
	main.view.runoff_area_picked.emit("a1")
	check(main.runoff_panel.selected_area == "a1" and main.runoff_panel.selected_handle == "", "area pick")
	check(main.handle_shortcut(_key(KEY_DELETE)), "delete not handled")
	check(main.session.runoff_views().is_empty(), "area not removed")
	main.pick(0)
	check(not main.runoff_panel.has_selection(), "element pick keeps the area selection")


func test_slice_pit_and_area_picks_replace_each_other() -> void:
	# Only one of a profile slice, a pit handle or a drivable area is selected at a time.
	var main := _main()
	main.session = Helpers.stadium()
	for panel in main.panels():
		panel.session = main.session
	main.view.session = main.session
	Helpers.add_area(main.session)
	main.profile_panel.set_editing(true)
	main.view.profile_tapped.emit(main.session.edge(TrackSession.EDGE_CENTRE)[20], 1.0)
	var slice: String = main.profile_panel.selected_slice
	check(slice != "", "slice not added")
	main.pick_runoff("a1/0", true)
	check(main.profile_panel.selected_slice == "" and main.runoff_panel.selected_handle == "a1/0", "area pick kept the slice")
	main.pick_profile_slice(slice)
	check(main.profile_panel.selected_slice == slice and not main.runoff_panel.has_selection(), "slice pick kept the area")
	main.pick_pit_handle("entry")
	check(main.profile_panel.selected_slice == "", "pit pick kept the slice")


func test_land_terrain_card_drives_the_map_and_inspector() -> void:
	# Editing shows points on the map; adding selects and shows the inspector; an element
	# pick clears it; Delete removes the point.
	var main := _main()
	main.terrain_panel.set_editing(true)
	check(main.view.terrain_editing, "view not editing")
	main.terrain_panel.add_button.button_pressed = true
	main.refresh()
	check(main.view.terrain_adding, "adding not passed on")
	main.view.terrain_tapped.emit(Vector2(50, 80))
	var id: String = main.terrain_panel.selected_point
	check(id != "" and main.terrain_inspector.visible, "point not added or inspector hidden")
	check(main.view.terrain_selected == id, "selection not passed on")
	main.view.terrain_point_moved.emit(id, Vector2(60, 90))
	check(main.session.land_points()[0]["at"] == Vector2(60, 90), "move not applied")
	main.pick(0)
	check(main.terrain_panel.selected_point == "", "element pick kept the point")
	# Picking the point clears a drivable area or slice selection.
	main.runoff_panel.selected_handle = "x"
	main.view.terrain_point_picked.emit(id)
	check(main.terrain_panel.selected_point == id, "point not picked")
	check(main.runoff_panel.selected_handle == "", "area selection kept")
	var key := InputEventKey.new()
	key.keycode = KEY_DELETE
	check(main.handle_shortcut(key), "delete not handled")
	check(main.session.land_points().is_empty(), "point not removed")


func test_terrain_curves_are_drawn_picked_and_deleted_on_the_map() -> void:
	# Drawing passes to the view; two taps make a two-point curve; a line tap on the
	# selected curve inserts a point; picking shows the inspector; Delete removes points.
	var main := _main()
	main.terrain_panel.set_editing(true)
	main.terrain_panel.curves.draw_button.button_pressed = true
	main.refresh()
	check(main.view.curve_drawing, "drawing not passed on")
	main.view.curve_tapped.emit(Vector2(0, -100))
	main.view.curve_tapped.emit(Vector2(100, -100))
	var curves: Array = main.session.land_curves()
	check(curves.size() == 1 and curves[0]["points"].size() == 2, "curve not drawn")
	var id: String = curves[0]["id"]
	main.terrain_panel.curves.draw_button.button_pressed = false
	main.view.curve_line_tapped.emit(id, 1, Vector2(50, -100))
	check(main.session.land_curves()[0]["points"].size() == 3, "line tap did not insert")
	main.view.curve_point_moved.emit(id, 1, Vector2(50, -110))
	check(main.session.land_curves()[0]["points"][1] == Vector2(50, -110), "move not applied")
	main.runoff_panel.selected_handle = "x"
	main.view.curve_point_picked.emit(id, 1)
	check(main.terrain_panel.curves.selected_index == 1 and main.curve_inspector.visible, "point not picked")
	check(main.view.curve_selected == id and main.view.curve_point_selected == 1, "selection not passed on")
	check(main.runoff_panel.selected_handle == "", "area selection kept")
	check(main.tools.selection_tool() == "terrain", "selection owner")
	var key := InputEventKey.new()
	key.keycode = KEY_DELETE
	check(main.handle_shortcut(key), "delete not handled")
	check(main.session.land_curves()[0]["points"].size() == 2, "point not removed")


func test_land_terrain_points_work_in_the_3d_preview() -> void:
	# A point added in the 3D preview, even on the road, is undoable, pickable and deletable.
	var main := _main()
	main.terrain_panel.set_editing(true)
	main.terrain_panel.add_button.button_pressed = true
	main.refresh()
	var preview: SubViewportContainer = main.map_area.preview
	check(preview.terrain_editing and preview.terrain_adding, "editing not passed to the preview")
	var on_road: Vector2 = main.session.edge(TrackSession.EDGE_CENTRE)[10]
	preview.terrain_tapped.emit(on_road)
	var id: String = main.terrain_panel.selected_point
	check(id != "" and preview.terrain_selected == id, "point not added or selection not passed on")
	check(main.session.undo() and main.session.land_points().is_empty(), "add not undone")
	check(main.session.redo(), "add not redone")
	main.terrain_panel.clear_selection()
	main.refresh()
	preview.terrain_point_picked.emit(id)
	check(main.terrain_panel.selected_point == id, "point not picked in the preview")
	var key := InputEventKey.new()
	key.keycode = KEY_DELETE
	check(main.handle_shortcut(key) and main.session.land_points().is_empty(), "point not deleted")


func test_kerbs_card_drives_the_map_and_inspector() -> void:
	# Default kerbs show on the map; editing and adding a kerb selects it and shows the
	# inspector; an end drag edits it; an element pick clears it; Delete removes it.
	var main := _main()
	main.kerb_panel.defaults_button.pressed.emit()
	check(main.view._kerbs.size() == main.session.kerbs().size(), "kerbs not on the map")
	main.kerb_panel.set_editing(true)
	check(main.view.kerb_editing, "view not editing")
	main.kerb_panel.add_button.button_pressed = true
	main.refresh()
	check(main.view.kerb_adding, "adding not passed on")
	var count: int = main.session.kerbs().size()
	main.view.kerb_tapped.emit(main.session.edge(TrackSession.EDGE_LEFT)[10])
	var id: String = main.kerb_panel.selected_kerb
	check(id != "" and main.kerb_inspector.visible, "kerb not added or inspector hidden")
	check(main.session.kerbs().size() == count + 1, "kerb count")
	check(main.view.kerb_selected == id, "selection not passed on")
	var before: float = main.kerb_panel.selected_view(main.session.kerbs())["length"]
	main.view.kerb_end_moved.emit(id, false, main.session.edge(TrackSession.EDGE_LEFT)[20])
	var after: float = main.kerb_panel.selected_view(main.session.kerbs())["length"]
	check(after != before, "end drag not applied")
	main.pick(0)
	check(main.kerb_panel.selected_kerb == "", "element pick kept the kerb")
	main.terrain_panel.selected_point = "x"
	main.view.kerb_picked.emit(id)
	check(main.kerb_panel.selected_kerb == id and main.terrain_panel.selected_point == "", "kerb not picked")
	var key := InputEventKey.new()
	key.keycode = KEY_DELETE
	check(main.handle_shortcut(key), "delete not handled")
	check(main.session.kerbs().size() == count, "kerb not removed")


func test_walls_card_drives_the_map_and_inspector() -> void:
	# Editing passes on; two taps add a wall and show the inspector; a handle drag
	# moves an end; an element pick clears it; Delete removes the wall.
	var main := _main()
	main.wall_panel.set_editing(true)
	main.wall_panel.add_button.button_pressed = true
	main.refresh()
	check(main.view.wall_editing and main.view.wall_adding, "editing not passed on")
	var centre: PackedVector2Array = main.session.edge(0)
	main.view.wall_tapped.emit(centre[2])
	check(main.view.wall_has_first, "first click not passed on")
	main.view.wall_tapped.emit(centre[12])
	var id: String = main.wall_panel.selected_wall
	check(id != "" and main.wall_inspector.visible, "wall not added or inspector hidden")
	check(main.view.wall_selected == id, "selection not passed on")
	var before: float = main.session.walls()[0]["length"]
	main.view.wall_handle_moved.emit(id + "/end", centre[20])
	check(main.session.walls()[0]["length"] > before, "end not moved")
	main.pick(0)
	check(main.wall_panel.selected_wall == "", "element pick kept the wall")
	main.terrain_panel.selected_point = "x"
	main.view.wall_picked.emit(id)
	check(main.wall_panel.selected_wall == id and main.terrain_panel.selected_point == "", "wall not picked")
	var key := InputEventKey.new()
	key.keycode = KEY_DELETE
	check(main.handle_shortcut(key), "delete not handled")
	check(main.session.walls().is_empty(), "wall not removed")



func test_trees_card_drives_the_map_and_inspector() -> void:
	# Editing passes on; two taps add a band and show the inspector; a handle drag
	# moves an end; another pick clears it; Delete removes the band.
	var main := _main()
	main.tree_panel.set_editing(true)
	main.tree_panel.add_button.button_pressed = true
	main.refresh()
	check(main.view.tree_editing and main.view.tree_adding, "editing not passed on")
	var centre: PackedVector2Array = main.session.edge(0)
	main.view.tree_tapped.emit(centre[2])
	check(main.view.tree_has_first, "first click not passed on")
	main.view.tree_tapped.emit(centre[12])
	var id: String = main.tree_panel.selected_band
	check(id != "" and main.tree_inspector.visible, "band not added or inspector hidden")
	check(main.view.tree_selected == id and main.tools.selection_tool() == "trees", "selection not passed on")
	var before: float = main.session.tree_bands()[0]["length"]
	main.view.tree_handle_moved.emit(id + "/end", centre[20])
	check(main.session.tree_bands()[0]["length"] > before, "end not moved")
	main.view.wall_picked.emit("w9")
	check(main.tree_panel.selected_band == "", "wall pick kept the band")
	main.terrain_panel.selected_point = "x"
	main.view.tree_band_picked.emit(id)
	check(main.tree_panel.selected_band == id and main.terrain_panel.selected_point == "", "band not picked")
	var key := InputEventKey.new()
	key.keycode = KEY_DELETE
	check(main.handle_shortcut(key), "delete not handled")
	check(main.session.tree_bands().is_empty(), "band not removed")

func test_structures_card_drives_the_map_and_inspector() -> void:
	# Editing passes on; a tap places the chosen kind and shows the inspector; a drag
	# moves it; another pick clears it; Delete removes it.
	var main := _main()
	main.structure_panel.set_editing(true)
	main.structure_panel.add_button.button_pressed = true
	main.refresh()
	check(main.view.structure_editing and main.view.structure_adding, "editing not passed on")
	main.view.structure_tapped.emit(Vector2(120, 40))
	var id: String = main.structure_panel.selected_structure
	check(id != "" and main.structure_inspector.visible, "structure not added or inspector hidden")
	check(main.view.structure_selected == id and main.tools.selection_tool() == "structures", "selection not passed on")
	main.view.structure_moved.emit(id, Vector2(200, 60))
	check(main.session.structures()[0]["at"] == Vector2(200, 60), "structure not moved")
	# The 3D preview places, moves and picks structures through the same card (T-251).
	var preview: SubViewportContainer = main.map_area.preview
	check(preview.structure_tool.editing and preview.structure_tool.adding == main.structure_panel.adding(), "editing not passed to the preview")
	preview.structure_moved.emit(id, Vector2(210, 70))
	check(main.session.structures()[0]["at"] == Vector2(210, 70), "structure not moved from the preview")
	main.structure_panel.add_button.button_pressed = true
	preview.structure_tapped.emit(Vector2(300, 90))
	check(main.session.structures().size() == 2, "structure not added from the preview")
	check(main.structure_panel.remove_selected() and main.session.structures().size() == 1, "added structure not removed")
	main.structure_panel.clear_selection()
	preview.structure_picked.emit(id)
	check(main.structure_panel.selected_structure == id, "structure not picked in the preview")
	main.view.wall_picked.emit("w9")
	check(main.structure_panel.selected_structure == "", "wall pick kept the structure")
	main.terrain_panel.selected_point = "x"
	main.view.structure_picked.emit(id)
	check(main.structure_panel.selected_structure == id and main.terrain_panel.selected_point == "", "structure not picked")
	main.view.tree_band_picked.emit("t9")
	check(main.structure_panel.selected_structure == "", "tree pick kept the structure")
	main.view.structure_picked.emit(id)
	var key := InputEventKey.new()
	key.keycode = KEY_DELETE
	check(main.handle_shortcut(key), "delete not handled")
	check(main.session.structures().is_empty(), "structure not removed")


func test_timing_card_drives_the_map() -> void:
	# Editing passes on; a tap adds a sector line; a drag moves it; an element pick
	# clears it; a pick selects it and clears others; Delete removes it.
	var main := _main()
	main.sector_panel.set_editing(true)
	main.sector_panel.add_button.button_pressed = true
	main.refresh()
	check(main.view.sector_editing and main.view.sector_adding, "editing not passed on")
	var centre: PackedVector2Array = main.session.edge(TrackSession.EDGE_CENTRE)
	main.view.sector_tapped.emit(centre[10])
	var id: String = main.sector_panel.selected_line
	check(id != "" and main.view._sectors.size() == 1, "line not added or not on the map")
	check(main.view.sector_selected == id and not main.view.sector_adding, "selection not passed on")
	var before: float = main.session.sector_lines()[0]["s"]
	main.view.sector_moved.emit(id, centre[20])
	check(main.session.sector_lines()[0]["s"] > before, "line not moved")
	main.pick(0)
	check(main.sector_panel.selected_line == "", "element pick kept the line")
	main.kerb_panel.selected_kerb = "x"
	main.view.sector_picked.emit(id)
	check(main.sector_panel.selected_line == id and main.kerb_panel.selected_kerb == "", "line not picked")
	check(main.handle_shortcut(_key(KEY_DELETE)), "delete not handled")
	check(main.session.sector_lines().is_empty(), "line not removed")


func test_grid_card_drives_the_map() -> void:
	# Editing passes on; a pick selects a slot and clears other picks; a drag moves it;
	# a tap adds a box; Delete removes the selected marker.
	var main := _main()
	main.session = Helpers.stadium()
	for panel in main.panels():
		panel.session = main.session
	main.view.session = main.session
	main.grid_panel.set_editing(true)
	main.refresh()
	check(main.view.marker_editing and not main.view.marker_adding, "editing not passed on")
	main.kerb_panel.selected_kerb = "x"
	main.view.marker_picked.emit("slot", 1)
	check(main.grid_panel.selected_kind == "slot" and main.kerb_panel.selected_kerb == "", "slot not picked")
	main.refresh()
	check(main.view.marker_selected_kind == "slot" and main.view.marker_selected_index == 1, "selection not passed on")
	var before: Vector2 = main.session.start_view()["slots"][1]["at"]
	main.view.marker_moved.emit("slot", 1, before + Vector2(2, 0))
	check(main.session.start_view()["slots"][1]["at"] != before, "slot not moved")
	main.pick(0)
	check(main.grid_panel.selected_kind == "", "element pick kept the slot")
	main.grid_panel.add_box_button.button_pressed = true
	main.refresh()
	check(main.view.marker_adding, "adding not passed on")
	main.view.marker_tapped.emit(before)
	check(main.session.start_view()["boxes"].size() == 13, "box not added")
	check(main.handle_shortcut(_key(KEY_DELETE)), "delete not handled")
	check(main.session.start_view()["boxes"].size() == 12, "box not removed")


func test_background_photo_card_drives_the_map() -> void:
	# Adding a photo and turning on editing shows its handles; a handle drag moves it;
	# marking passes clicks on to the card as scale marks.
	var main := _main()
	var image := Image.create_empty(200, 100, false, Image.FORMAT_RGB8)
	image.fill(Color.OLIVE)
	check(main.photo_panel.load_image(image), "photo not added")
	main.photo_panel.edit_toggle.button_pressed = true
	main.refresh()
	check(main.view.photo_editing and main.view.photo_handles_live(), "view not editing")
	var centre: Vector2 = main.session.photo_view()["centre"]
	main.view.photo_drag_started.emit(TrackSession.photo_handles()[0], centre)
	main.view.photo_dragged.emit(centre + Vector2(5, 0))
	main.view.photo_drag_ended.emit()
	check(main.session.photo_view()["centre"].is_equal_approx(centre + Vector2(5, 0)), "drag not applied")
	main.photo_panel.mark_button.button_pressed = true
	check(main.view.photo_marking, "marking not passed on")
	main.view.photo_marked.emit(Vector2(1, 2))
	check(main.view.photo_marks == PackedVector2Array([Vector2(1, 2)]), "mark not passed on")


func test_menu_bar_and_view_column_are_built_and_linked() -> void:
	var main := _main()
	check(main.menu_bar.is_inside_tree() and main.view_column.is_inside_tree(), "shell parts")
	check(main.menu_bar.popups.has("File") and main.menu_bar.popups.has("Help"), "menus")
	check(main.details_dialog.is_ancestor_of(main.export_panel), "export panel in its dialog")
	main.view_column.buttons[MapArea.View.ELEVATION].pressed.emit()
	check(main.map_area.current == MapArea.View.ELEVATION, "column does not switch")
	main.map_area.show_view(MapArea.View.PREVIEW)
	check(main.view_column.buttons[MapArea.View.PREVIEW].button_pressed, "column does not follow")


func test_menu_status_shows_the_file_export_and_live_state() -> void:
	var main := _main()
	check(main.menu_bar.status.text == main.FileActions.UNTITLED, main.menu_bar.status.text)
	main.export_panel.export_status.text = "Exported at 08:26"
	main.export_panel.export_status.visible = true
	main.export_panel.live.button_pressed = true
	main.refresh_menu_status()
	check(main.menu_bar.status.text.contains("Exported at 08:26 to Assetto Corsa"), main.menu_bar.status.text)
	check(main.menu_bar.status.text.ends_with(main.STATUS_LIVE_TEXT), "live")
	main.on_exported(false, "Export failed: x")
	check(main.status.visible and main.status.text.contains("failed"), "export message")


func test_export_commands_report_an_export_that_cannot_start() -> void:
	var main := _main()
	main.export_panel.out_dir.text = ""
	check(not main.export_track(), "export with no folder started")
	check(not main.export_with("assetto_corsa"), "export_with started")
	check(main.export_target.id() == "assetto_corsa", "target")


func test_the_quick_export_command_exports_directly_without_changing_the_repeat_preset() -> void:
	var main := _main()
	main.export_panel.out_dir.text = ""
	var before: String = main.last_preset
	# With no folder the export cannot start, but the quick target is still chosen.
	check(not main.quick_export(), "quick export started")
	check(main.export_target.id() == "assetto_corsa", "target")
	check(main.last_preset == before, "repeat preset kept")
	check(main.commands.find("quick_export").label == EditorCommands.QUICK_EXPORT_TEXT, "menu entry")


func test_choosing_the_blender_toolkit_makes_it_the_current_target() -> void:
	var main := _main()
	main.export_panel.out_dir.text = ""
	# With no folder the export cannot start, but the target is still chosen.
	check(not main.export_with("blender_toolkit"), "export_with started")
	check(main.export_target.id() == "blender_toolkit", "target")


func test_the_polished_export_opens_and_says_when_it_cannot_run() -> void:
	var main := _main()
	check(main.commands.find("export").label == "Export...", "menu item")
	main.show_export()
	check(main.export_dialog.visible, "dialog")
	main.export_dialog.hide()
	# A request with nothing ticked fails before any stage and says why (a faked computer
	# that has Blender, so the test does not depend on this one).
	var tools: RefCounted = main.polish_runner.blender_runner.tools
	tools.env = func(_name: String) -> String: return "/fake"
	tools.file_exists = func(_path: String) -> bool: return true
	main.blender_reader.version_probe = func(_path: String) -> String: return "Blender 5.2.6"
	main.on_polish_requested(PolishRequest.new())
	check(main.status_card.visible and main.status_card.label.text == PolishRequest.NO_FORMAT_TEXT, "no reason shown")


func test_a_confirmed_request_is_remembered_and_names_export_again() -> void:
	var main := _main()
	var request := PolishRequest.new()
	request.preset = ExportPresets.AC_POLISHED
	request.set_format(PolishRequest.FORMAT_KN5, true)
	main.on_export_requested(request)
	check(main.last_preset == ExportPresets.AC_POLISHED and main.last_formats == ["kn5"], "not remembered")
	check(main.commands.find("export_again").label == "Export again (AC polished)", main.commands.find("export_again").label)
	main.polish_console.hide()


func test_export_again_repeats_the_last_preset_without_a_dialog() -> void:
	var main := _main()
	main.export_panel.out_dir.text = ""
	main.last_preset = ExportPresets.QUICK_AC
	check(not main.export_again(), "quick export with no folder started")
	check(not main.export_dialog.visible, "dialog opened")
	main.last_preset = ExportPresets.CUSTOM
	main.last_formats = []
	check(not main.export_again(), "custom with nothing ticked started")
	check(main.status_card.label.text == PolishRequest.NO_FORMAT_TEXT, main.status_card.label.text)
	main.last_preset = ExportPresets.EVERYTHING
	main.last_formats = []
	main.export_panel.out_dir.text = "/tmp/x"
	var tools: RefCounted = main.polish_runner.blender_runner.tools
	tools.env = func(_name: String) -> String: return ""
	tools.file_exists = func(_path: String) -> bool: return false
	check(not main.export_again(), "polished export started")
	check(main.export_dialog.visible, "the dialog opens to explain what Blender needs")
	main.export_dialog.hide()


func test_a_polished_export_without_blender_opens_the_dialog_instead_of_starting() -> void:
	var main := _main()
	var tools: RefCounted = main.polish_runner.blender_runner.tools
	tools.env = func(_name: String) -> String: return ""
	tools.file_exists = func(_path: String) -> bool: return false
	check(not main.on_polish_requested(PolishRequest.new()), "not started")
	check(main.export_dialog.visible and main.export_dialog.strip.visible, "dialog shows the Blender strip")
	check(not main.polish_console.visible, "no console for a run that never started")
	main.export_dialog.hide()


func test_the_polished_export_reports_how_the_packet_stage_ended() -> void:
	var main := _main()
	main.on_polish_finished(true, "Wrote it")
	check(main.status_card.label.text == "Wrote it", "success shown")
	check(not main.polish_console.visible, "console stays closed on success")
	main.on_polish_finished(false, "No layout")
	check(main.status_card.label.text == "No layout", "failure shown")
	check(main.polish_console.visible, "console opens on failure")
	main.polish_console.hide()


func test_the_polished_exports_steps_reach_the_console_once() -> void:
	var main := _main()
	main.polish_console.clear()
	# The runner sends each step as progress and as a log line, and the end as a log line
	# and `finished`; the console must show each once.
	main.polish_runner.progress.emit("Blender, step 1 of 18: Reading", 0.1)
	main.polish_runner.log.emit("Blender, step 1 of 18: Reading", false)
	main.polish_runner.log.emit("The build failed", false)
	main.polish_runner.finished.emit(false, "The build failed")
	# Two steps, then the quick-export hint a failure adds.
	check(main.polish_console.log.lines.size() == 3, "lines %s" % [main.polish_console.log.lines])
	check(main.polish_console.log.lines[2].contains("Quick AC export"), "hint shown")
	check(main.status_card.label.text == "The build failed", "status shown")
	main.polish_console.hide()


func test_the_export_console_shows_the_polished_exports_log() -> void:
	var main := _main()
	main.on_polish_log("12:00:00 out from blender", true)
	main.on_polish_log("started", false)
	check(main.polish_console.log.lines.size() == 2, "two lines")
	check(main.polish_console.log.lines[0] == "12:00:00 out from blender", "raw kept as is")
	check(main.commands.find("export_console") != null, "menu item")
	main.show_export_console()
	check(main.polish_console.visible, "console shown")
	main.polish_console.hide()


func test_every_status_message_is_also_in_the_console() -> void:
	var main := _main()
	main.show_status("Saved it", false)
	check(main.polish_console.log.text().contains("Saved it"), "status in console")
	var before: int = main.polish_console.log.lines.size()
	main.show_status("", false)
	check(main.polish_console.log.lines.size() == before, "clearing adds nothing")


func test_dialogs_open() -> void:
	var main := _main()
	main.show_track_details()
	check(main.details_dialog.visible, "track details")
	main.details_dialog.hide()
	main.show_preferences()
	check(main.preferences_dialog.visible, "preferences")
	main.preferences_dialog.hide()
	var before: int = main.get_child_count()
	main.show_shortcuts()
	# Dialogs are exclusive: close the shortcuts before opening About, as a user must.
	(main.get_child(main.get_child_count() - 1) as Window).hide()
	main.show_about()
	(main.get_child(main.get_child_count() - 1) as Window).hide()
	main.show_getting_started()
	check(main.get_child_count() == before + 3, "help dialogs")


func test_global_dialogs_share_the_global_look() -> void:
	var main := _main()
	for dialog: AcceptDialog in [main.details_dialog, main.preferences_dialog]:
		check(dialog.theme_type_variation == EditorTheme.GLOBAL_DIALOG_VARIATION, "look")
	check(main.preferences_place.dialog == main.preferences_dialog, "preferences place")
	check(main.details_place.dialog == main.details_dialog, "details place")


func test_quit_ends_the_app_through_end_app() -> void:
	var main := _main()
	var ended := []
	main.end_app = func() -> void: ended.append(true)
	main.quit()
	check(ended.size() == 1, "not ended")


func test_fit_view_fits_the_showing_view_and_deselect_clears() -> void:
	var main := _main()
	main.view._fit_pending = false
	main.fit_view()
	check(main.view._fit_pending, "map not fitted")
	main.map_area.show_view(MapArea.View.ELEVATION)
	main.fit_view()
	main.map_area.show_view(MapArea.View.PREVIEW)
	main.map_area.preview.orbit.target = Vector3(9999, 0, 9999)
	main.fit_view()
	check(main.map_area.preview.orbit.target.distance_to(Vector3(9999, 0, 9999)) > 100.0, "3D preview not framed")
	main.session.select(1)
	main.deselect()
	check(main.session.selected() == -1, "not deselected")


func test_escape_backs_out_selection_then_tool() -> void:
	var main := _main()
	main.tools.open("kerbs")
	main.tools.open("track")
	main.pick(1)
	check(main.handle_shortcut(_key(KEY_ESCAPE)) and main.session.selected() == -1, "selection kept")
	check(main.tool_card.open_id == "track", "tool closed too early")
	check(main.handle_shortcut(_key(KEY_ESCAPE)) and main.tool_card.open_id == "", "tool kept")
	check(not main.handle_shortcut(_key(KEY_ESCAPE)), "nothing left to leave")


func test_deselect_clears_line_and_elevation_points() -> void:
	var main := _main()
	main.line_panel.selected_point = "x"
	main.elevation_panel.selected_point = "y"
	main.deselect()
	check(main.line_panel.selected_point == "" and main.elevation_panel.selected_point == "", "points kept")


func test_ctrl_k_and_the_search_button_open_the_palette() -> void:
	var main := _main()
	check(main.handle_shortcut(_key(KEY_K, true)) and main.palette.visible, "ctrl+k")
	main.palette.hide()
	main.menu_bar.search_button.pressed.emit()
	check(main.palette.visible and main.palette.list.item_count > 0, "search button")
	main.palette.hide()


func test_single_keys_open_tools() -> void:
	var main := _main()
	check(main.handle_shortcut(_key(KEY_W)) and main.tool_card.open_id == "walls", "W")
	check(main.handle_shortcut(_key(KEY_W)) and main.tool_card.open_id == "", "W again closes")


func test_units_change_shows_lengths_in_feet() -> void:
	var main := _main()
	main.preferences_dialog.set_units(Units.System.IMPERIAL)
	check(main.layout_panel.length_label.text.ends_with("ft (open)") or main.layout_panel.length_label.text.contains(" ft "), main.layout_panel.length_label.text)
	check(main.element_list.list.get_item_text(0).contains("ft"), main.element_list.list.get_item_text(0))
	main.show_status("ends 10 m apart", true)
	check(main.status.text == "ends 33 ft apart", main.status.text)
	main.set_units(Units.System.METRIC)
	check(main.element_list.list.get_item_text(0).ends_with(" m"), "back to metric")


func test_the_split_marker_shows_only_while_the_track_tool_is_open() -> void:
	var main := _main()
	main.tools.open("track")
	main.pick(0)
	main.element_list.set_splitting(true)
	check(not main.view._split.is_empty(), "marker not shown in the track tool")
	main.tools.open("kerbs")
	check(main.view._split.is_empty(), "marker shown in another tool")
	main.tools.open("track")
	check(main.view._split.is_empty(), "marker kept after leaving the track tool")


func test_an_edit_that_pushes_the_element_off_screen_refits_the_map() -> void:
	var main := _main()
	main.view.size = Vector2(600, 400)
	main.tools.open("track")
	main.pick(0)
	main.view.camera.zoom_at(Vector2.ZERO, 50.0)
	main.view._fit_pending = false
	main.follow_edit()
	check(main.view._fit_pending, "map did not follow the element")


func test_a_save_shows_a_notice_and_the_unsaved_dot_follows_edits() -> void:
	var main := _main()
	check(not main.menu_bar.status.text.begins_with(main.UNSAVED_MARK), "dot on a clean track")
	main.session.append("straight")
	main.on_edited()
	check(main.menu_bar.status.text.begins_with(main.UNSAVED_MARK), "no dot after an edit")
	var dir := Helpers.temp_folder("main-saved")
	var path := dir.path_join("Dot.stbtrack")
	check(main.file_actions.save_file(path), "save failed")
	check(main.status.text == main.SAVED_TEXT % "Dot.stbtrack" and main.status_card.visible, "no Saved notice: %s" % main.status.text)
	check(main.menu_bar.status.text == "Dot.stbtrack", "dot after saving: %s" % main.menu_bar.status.text)
	main.session.undo()
	main.on_edited()
	check(main.menu_bar.status.text.begins_with(main.UNSAVED_MARK), "no dot after undo")
	Helpers.remove_folder(dir)


func test_the_message_history_command_opens_a_dialog() -> void:
	var main := _main()
	main.show_error("first problem")
	check(main.commands.find("history") != null, "no command")
	var before: int = main.get_child_count()
	main.show_history()
	check(main.get_child_count() == before + 1, "no dialog")
	var dialog: AcceptDialog = main.get_child(main.get_child_count() - 1)
	var scroll: ScrollContainer = dialog.find_children("*", "ScrollContainer", true, false)[0]
	check((scroll.get_child(0) as Label).text.contains("first problem"), "message missing")
	dialog.hide()


func test_the_grid_cards_pit_lane_link_opens_the_pit_lane_tool() -> void:
	var main := _main()
	main.grid_panel.pit_lane_requested.emit()
	check(main.tool_card.open_id == Tools.PIT_ID, "pit lane card not opened: %s" % main.tool_card.open_id)


func test_wheel_button_drives_and_the_layers_chip_follows_the_map() -> void:
	var main := _main()
	check(main.layers_chip.visible, "the chip shows with the map")
	main.view_column.drive_button.button_pressed = true
	check(main.map_area.current == MapArea.View.PREVIEW, "wheel opens the preview")
	check(main.map_area.preview.drive.active == main.view_column.drive_button.button_pressed, "button follows the drive")
	check(not main.layers_chip.visible, "the chip hides off the map")
	main.view_column.drive_button.button_pressed = false
	check(not main.map_area.preview.drive.active, "wheel off leaves the drive")
	main.map_area.preview.start_drive()
	main.map_area.show_view(MapArea.View.MAP)
	check(not main.map_area.preview.drive.active and main.layers_chip.visible, "leaving the preview ends the drive")


func test_layers_chip_opens_the_popover_above_itself() -> void:
	var main := _main()
	main.layers_chip.pressed.emit(main.layers_chip.button)
	check(main.layers_popover.visible, "popover open")
	main.layers_popover.hide()

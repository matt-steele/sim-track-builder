## Unit tests for ui/photo_panel.gd.
extends "res://tests/unit_test.gd"

const PhotoPanel := preload("res://ui/photo_panel.gd")
const Helpers := preload("res://tests/helpers.gd")


## A panel on the stadium, with a 400 by 200 photo added when `with_photo`.
func _panel(with_photo := true) -> VBoxContainer:
	var panel: VBoxContainer = add(PhotoPanel.new())
	panel.setup(Helpers.stadium())
	if with_photo:
		var image := Image.create_empty(400, 200, false, Image.FORMAT_RGB8)
		image.fill(Color.DARK_GREEN)
		check(panel.load_image(image), "photo not added")
	return panel


## Records the panel's failure messages.
func _errors(panel: VBoxContainer) -> Array[String]:
	var errors: Array[String] = []
	panel.failed.connect(func(m: String) -> void: errors.append(m))
	return errors


func test_a_plain_track_offers_to_add_a_photo() -> void:
	var panel := _panel(false)
	check(panel.state_label.text == PhotoPanel.NONE_TEXT, "summary")
	check(panel.add_button.text == PhotoPanel.ADD_TEXT, "add text")
	check(not panel.settings.visible and not panel.remove_button.visible, "settings shown")
	check(not panel.editing(), "editing without a photo")
	check(panel.dialog.file_mode == FileDialog.FILE_MODE_OPEN_FILE and panel.dialog.get_parent() == panel, "dialog")


func test_a_photo_shows_its_settings() -> void:
	var panel := _panel()
	panel.refresh()
	var view: Dictionary = panel.session.photo_view()
	check(view["has_image"], "no image")
	check(panel.add_button.text == PhotoPanel.REPLACE_TEXT, "replace text")
	check(panel.settings.visible and panel.remove_button.visible, "settings hidden")
	check(panel.state_label.text == PhotoPanel.STATE_TEXT % [view["width"], 0.0], "summary " + panel.state_label.text)
	check(panel.show_toggle.button_pressed and not panel.lock_toggle.button_pressed, "toggles")
	check_near(panel.opacity_slider.value, view["opacity"], "opacity")
	check_near(panel.opacity_slider.min_value, TrackSession.photo_min_opacity(), "min opacity")


func test_settings_edit_the_photo() -> void:
	var panel := _panel()
	panel.show_toggle.toggled.emit(false)
	panel.lock_toggle.toggled.emit(true)
	panel.opacity_slider.value_changed.emit(0.4)
	var view: Dictionary = panel.session.photo_view()
	check(view["hidden"] and view["locked"], "toggles did not edit")
	check_near(view["opacity"], 0.4, "opacity")
	panel.refresh()
	check(panel.mark_button.disabled, "marking allowed while locked")


func test_load_path_reads_files_and_reports_bad_ones() -> void:
	var panel := _panel(false)
	var errors := _errors(panel)
	var folder := Helpers.temp_folder("photo-panel")
	var path := folder.path_join("aerial.png")
	var image := Image.create_empty(300, 100, false, Image.FORMAT_RGBA8)
	image.fill(Color.GRAY)
	image.save_png(path)
	check(panel.load_path(path), "png refused")
	check(panel.session.photo_media_type() == "image/jpeg", "not re-encoded")
	check(not panel.load_path(folder.path_join("none.png")) and errors.size() == 1, "missing accepted")
	Helpers.remove_folder(folder)


func test_editing_and_remove() -> void:
	var panel := _panel()
	panel.edit_toggle.button_pressed = true
	check(panel.editing(), "not editing")
	panel.mark_button.button_pressed = true
	check(panel.marking(), "not marking")
	check(panel.remove_photo(), "remove refused")
	check(panel.session.photo_view().is_empty(), "photo kept")
	check(not panel.editing() and not panel.marking(), "modes kept")
	var errors := _errors(panel)
	check(not panel.remove_photo() and errors.size() == 1, "second remove accepted")


func test_two_marks_scale_the_photo() -> void:
	var panel := _panel()
	var width: float = panel.session.photo_view()["width"]
	panel.set_marking(true)
	panel.refresh()
	check(panel.mark_label.text == PhotoPanel.MARK_FIRST_TEXT and not panel.apply_button.visible, "first prompt")
	panel.add_mark(Vector2(0, 0))
	panel.refresh()
	check(panel.mark_label.text == PhotoPanel.MARK_SECOND_TEXT, "second prompt")
	panel.add_mark(Vector2(0, 50))
	panel.refresh()
	check(panel.apply_button.visible and panel.distance_box.visible, "distance hidden")
	check_near(panel.distance_box.value, 50.0, "distance starts at the map distance")
	check(panel.mark_label.text == PhotoPanel.MARKED_TEXT % 50.0, "marked prompt")
	panel.distance_box.value = 100.0
	check(panel.apply_scale(), "scale refused")
	check_near(panel.session.photo_view()["width"], width * 2.0, "width", 0.01)
	check(not panel.marking() and panel.marks.is_empty(), "still marking")


func test_marks_start_over_and_apply_needs_two() -> void:
	var panel := _panel()
	var errors := _errors(panel)
	panel.set_marking(true)
	check(not panel.apply_scale() and errors.size() == 1, "applied with no marks")
	for at in [Vector2(0, 0), Vector2(10, 0), Vector2(5, 5)]:
		panel.add_mark(at)
	check(panel.marks.size() == 1 and panel.marks[0] == Vector2(5, 5), "third click did not start over")
	panel.add_mark(Vector2(5, 5.1))
	check(not panel.apply_scale() and errors.size() == 2, "marks too close accepted")


func test_handle_drags_edit_through_the_session() -> void:
	var panel := _panel()
	var errors := _errors(panel)
	var centre: Vector2 = panel.session.photo_view()["centre"]
	check(panel.begin_drag("move", centre), "drag refused")
	check(panel.drag_to(centre + Vector2(10, 0)), "drag step refused")
	panel.end_drag()
	check(panel.session.photo_view()["centre"].is_equal_approx(centre + Vector2(10, 0)), "did not move")
	check(not panel.begin_drag("spin", centre) and errors.size() == 1, "unknown handle accepted")
	check(not panel.drag_to(centre) and errors.size() == 2, "drag without a start accepted")


func test_a_missing_image_is_reported() -> void:
	var panel := _panel(false)
	var text := '{"format":"stb-track","version":2,"track":%s,"background":{"assetId":"img-gone","centreX":0,"centreY":0,"rotationRad":0,"widthM":100,"aspect":1,"opacity":0.5}}'
	var folder := Helpers.temp_folder("photo-missing")
	var source := folder.path_join("a.stbtrack")
	check(panel.session.save_file(source, "") == "", "save")
	var saved := FileAccess.get_file_as_string(source)
	var track := JSON.stringify(JSON.parse_string(saved)["scenario"]["track"])
	var path := folder.path_join("b.stbtrack")
	var f := FileAccess.open(path, FileAccess.WRITE)
	f.store_string(text % track)
	f.close()
	check(panel.session.open_file(path) == "", "open")
	panel.refresh()
	check(panel.state_label.text.ends_with(PhotoPanel.MISSING_TEXT), "missing not said: " + panel.state_label.text)
	Helpers.remove_folder(folder)


func test_set_editing_shows_the_frame_and_reports() -> void:
	var panel := _panel()
	var changes := []
	panel.selection_changed.connect(func() -> void: changes.append(true))
	panel.set_editing(true)
	check(panel.editing() and changes.size() == 1, "editing not on")
	panel.set_editing(false)
	check(not panel.editing(), "editing not off")


func test_photo_dialog_has_a_remembered_place() -> void:
	# Built through setup, so the dialog joins the panel and is freed with it.
	var panel := _panel(false)
	check(panel.place.dialog == panel.dialog, "place")


func test_tracing_and_marking_take_turns_at_map_clicks() -> void:
	var panel := _panel()
	panel.set_marking(true)
	panel.trace.set_tracing(true)
	check(panel.trace.tracing() and not panel.marking(), "tracing did not stop marking")
	panel.set_marking(true)
	check(panel.marking() and not panel.trace.tracing(), "marking did not stop tracing")


func test_closing_the_card_stops_tracing_and_a_fit_is_noticed() -> void:
	var panel := _panel()
	var notices: Array[String] = []
	panel.noticed.connect(func(m: String) -> void: notices.append(m))
	panel.trace.set_tracing(true)
	panel.set_editing(false)
	check(not panel.trace.tracing(), "still tracing")
	for i in 24:
		var a := deg_to_rad(15.0 * i)
		panel.trace.add_point(Vector2(80.0 * cos(a), 80.0 * sin(a)))
	check(panel.trace.fit(), "fit refused")
	check(notices.size() == 1 and notices[0].begins_with("Traced"), "notice")


func test_adding_a_photo_asks_for_the_rights_notice_before_the_file_picker() -> void:
	var panel := _panel(false)
	check(panel.rights.get_parent() == panel and panel.rights.notice.text == TrackSession.photo_rights_notice(), "notice wired")
	panel.add_button.pressed.emit()
	check(panel.rights.visible and not panel.dialog.visible, "notice first, then nothing else")
	# Declining leaves the picker shut.
	panel.rights.hide()
	check(not panel.dialog.visible, "picker opened without accepting")
	# Accepting opens it.
	panel.add_button.pressed.emit()
	panel.rights.get_ok_button().pressed.emit()
	check(panel.dialog.visible, "picker did not open after accepting")

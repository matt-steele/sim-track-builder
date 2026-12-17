## Unit tests for ui/preview3d/sky_panel.gd.
extends "res://tests/unit_test.gd"

const SkyPanel := preload("res://ui/preview3d/sky_panel.gd")
const Helpers := preload("res://tests/helpers.gd")


## A panel set up from the core's options and showing the new track's sky.
func _panel() -> PanelContainer:
	var panel: PanelContainer = add(SkyPanel.new())
	panel.setup(JSON.parse_string(TrackSession.sky_options_json()))
	var state: Dictionary = JSON.parse_string(Helpers.stadium().sky_json())
	panel.show_state(state["settings"], state["golden_hour_h"])
	return panel


func test_setup_lists_the_core_weathers_and_ranges() -> void:
	var panel := _panel()
	check(panel.weather_box.item_count == 3 and panel.weather_ids[2] == "overcast", "weathers")
	check_near(panel.time_slider.max_value, 24.0, "a day")
	check_near(panel.latitude_box.max_value, 90.0, "latitude range from the core")


func test_clock_text_shows_hours_and_minutes() -> void:
	check(SkyPanel.clock_text(14.5) == "14:30", "half past two")
	check(SkyPanel.clock_text(0.0) == "00:00", "midnight")
	check(SkyPanel.clock_text(9.25) == "09:15", "quarter past nine")


func test_show_state_fills_the_controls_without_reporting() -> void:
	var panel := _panel()
	var seen := [0]
	panel.sky_changed.connect(func(_s: Dictionary) -> void: seen[0] += 1)
	var state: Dictionary = JSON.parse_string(Helpers.stadium().sky_json())
	state["settings"]["timeH"] = 9.5
	state["settings"]["location"] = {"latitudeDeg": 36.584, "longitudeDeg": -121.753}
	panel.show_state(state["settings"], 16.0)
	check(seen[0] == 0, "filling is not an edit")
	check(panel.place_box.button_pressed and panel.latitude_box.editable, "place on")
	check_near(panel.latitude_box.value, 36.584, "latitude")
	check(panel.time_label.text == "09:30", "time readout")
	check(not panel.golden_button.disabled, "golden hour available")
	panel.show_state(state["settings"], -1.0)
	check(panel.golden_button.disabled, "golden hour unavailable")


func test_settings_round_trip_in_the_cores_form() -> void:
	var panel := _panel()
	panel.place_box.button_pressed = true
	panel.latitude_box.value = 36.584
	panel.longitude_box.value = -121.753
	panel.zone_box.value = -8.0
	var settings: Dictionary = panel.settings()
	check(settings["location"]["latitudeDeg"] == 36.584, "place")
	check(settings["utcOffsetH"] == -8.0, "zone")
	var session := Helpers.stadium()
	check(session.set_sky_json(JSON.stringify(settings)) == "", "the core accepts what the card writes")
	panel.place_box.button_pressed = false
	check(panel.settings()["location"] == null, "no place")


func test_edits_are_reported_and_weather_asks_the_core() -> void:
	var panel := _panel()
	var seen := []
	panel.sky_changed.connect(func(s: Dictionary) -> void: seen.append(s["timeH"]))
	panel.time_slider.value = 8.0
	check(seen == [8.0], "time edit reported: %s" % [seen])
	check(panel.time_label.text == "08:00", "time readout follows")
	var asked := []
	panel.preset_requested.connect(func(id: String) -> void: asked.append(id))
	panel.weather_box.select(2)
	panel.weather_box.item_selected.emit(2)
	check(asked == ["overcast"], "asked for overcast: %s" % [asked])


func test_golden_hour_button_moves_the_time_and_errors_show() -> void:
	var panel := _panel()
	panel.golden_button.pressed.emit()
	var golden: float = JSON.parse_string(Helpers.stadium().sky_json())["golden_hour_h"]
	check_near(panel.time_slider.value, golden, "time at golden hour", 0.13)
	panel.show_error("bad date")
	check(panel.error_label.text == "bad date", "error shown")
	panel.show_state(panel.settings(), 16.0)
	check(panel.error_label.text == "", "error cleared on refill")


func test_setup_lists_the_core_photo_skies_after_the_drawn_sky() -> void:
	var panel := _panel()
	check(panel.photo_box.item_count == 5, "drawn sky and four photos")
	check(panel.photo_box.get_item_metadata(0) == null, "the first is the drawn sky")
	check(panel.photo_box.get_item_metadata(1) == "clearNoon", "ids come from the core")


func test_choosing_a_photo_is_reported_and_turns_off_the_weather() -> void:
	var panel := _panel()
	var seen: Array[Dictionary] = []
	panel.sky_changed.connect(func(s: Dictionary) -> void: seen.append(s))
	panel.photo_box.select(3)
	panel.photo_box.item_selected.emit(3)
	check(not seen.is_empty() and seen[-1]["hdri"] == "sunset", "the choice is in the settings")
	var state: Dictionary = JSON.parse_string(Helpers.stadium().sky_json())
	state["settings"]["hdri"] = "sunset"
	panel.show_state(state["settings"], 16.0)
	check(panel.photo_box.selected == 3, "the card shows it")
	check(panel.weather_box.disabled and not panel.cover_slider.editable, "weather off")
	state["settings"].erase("hdri")
	panel.show_state(state["settings"], 16.0)
	check(panel.photo_box.selected == 0 and not panel.weather_box.disabled, "back to drawn")
	check(panel.settings()["hdri"] == null, "no photo saved")


func test_the_card_is_a_floating_card_dragged_by_its_header() -> void:
	var panel := _panel()
	var parent := Control.new()
	parent.size = Vector2(1000, 700)
	add(parent)
	panel.get_parent().remove_child(panel)
	parent.add_child(panel)
	panel.show_card(true)
	check(panel.visible and panel.card_id == SkyPanel.CARD_ID and panel.header != null, "a floating card")
	var before: Vector2 = panel.position
	panel.begin_drag(before + Vector2(10, 10))
	panel.drag_to(before + Vector2(-90, 110))
	panel.end_drag()
	check(panel.position != before, "moved by the drag")
	panel.reset_position()
	check(panel.position == before, "double-click puts it back")


func test_the_default_place_is_left_of_the_view_column() -> void:
	var panel := _panel()
	var at: Vector2 = panel.default_position(Vector2(1000, 700))
	check(at.x + panel.size.x <= 1000.0 - SkyPanel.KEEP_RIGHT_PX + 0.01, "clear of the column")
	panel.show_card(false)
	check(not panel.visible, "hidden")

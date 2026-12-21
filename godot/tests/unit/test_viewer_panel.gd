## Unit tests for addons/stbg_viewer/viewer_panel.gd.
extends "res://tests/unit_test.gd"

const ViewerPanel := preload("res://addons/stbg_viewer/viewer_panel.gd")


func _panel() -> ViewerPanel:
	return add(ViewerPanel.new())


func test_playback_row_starts_hidden() -> void:
	check(not _panel().playback_row.visible, "hidden until the driver's eye is chosen")


func test_set_playback_visible_toggles_the_row() -> void:
	var panel := _panel()
	panel.set_playback_visible(true)
	check(panel.playback_row.visible, "shown")


func test_show_hour_sets_slider_and_text_without_a_signal() -> void:
	var panel := _panel()
	var heard: Array[float] = []
	panel.hour_changed.connect(func(hour: float) -> void: heard.append(hour))
	panel.show_hour(7.5)
	check_near(panel.time_slider.value, 7.5, "slider")
	check(panel.time_text.text == "07:30" and heard.is_empty(), "text, no signal")


func test_moving_the_slider_emits_hour_changed() -> void:
	var panel := _panel()
	var heard: Array[float] = []
	panel.hour_changed.connect(func(hour: float) -> void: heard.append(hour))
	panel.time_slider.value = 18.0
	check(heard.size() == 1 and absf(heard[0] - 18.0) < 0.01, "emitted")
	check(panel.time_text.text == "18:00", "text follows")


func test_show_progress_and_playing() -> void:
	var panel := _panel()
	panel.show_progress(0.5, "10 / 20 m")
	check_near(panel.scrub_slider.value, 0.5, "scrub")
	check(panel.progress_text.text == "10 / 20 m", "text")
	panel.show_playing(true)
	check(panel.play_button.text == ViewerPanel.PAUSE_TEXT, "pause shown")
	panel.show_playing(false)
	check(panel.play_button.text == ViewerPanel.PLAY_TEXT, "play shown")


func test_driver_choice_can_be_disabled_and_mode_selected() -> void:
	var panel := _panel()
	panel.set_driver_available(false)
	check(panel.mode_box.is_item_disabled(ViewerPanel.MODE_DRIVER), "disabled")
	panel.set_driver_available(true)
	panel.show_mode(ViewerPanel.MODE_DRIVER)
	check(not panel.mode_box.is_item_disabled(ViewerPanel.MODE_DRIVER) and panel.mode_box.selected == ViewerPanel.MODE_DRIVER, "selected")


func test_buttons_and_pickers_emit_their_signals() -> void:
	var panel := _panel()
	var log: Array[String] = []
	panel.play_toggled.connect(func() -> void: log.append("play"))
	panel.speed_changed.connect(func(i: int) -> void: log.append("speed%d" % i))
	panel.mode_changed.connect(func(m: int) -> void: log.append("mode%d" % m))
	panel.scrubbed.connect(func(s: float) -> void: log.append("scrub"))
	panel.play_button.pressed.emit()
	panel.speed_box.item_selected.emit(2)
	panel.mode_box.item_selected.emit(1)
	panel.scrub_slider.value = 0.4
	check(log == ["play", "speed2", "mode1", "scrub"], str(log))

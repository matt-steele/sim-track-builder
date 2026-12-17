## Unit tests for ui/preview3d/drive_bar.gd.
extends "res://tests/unit_test.gd"

const DriveBar := preload("res://ui/preview3d/drive_bar.gd")
const DriveCamera := preload("res://ui/preview3d/drive_camera.gd")
const Units := preload("res://ui/units.gd")


## A camera on a 2000 m line, 500 m along and playing at 72 km/h.
func _camera() -> RefCounted:
	var cam: RefCounted = DriveCamera.new()
	cam.set_line(2000.0, true)
	cam.s = 500.0
	cam.playing = true
	cam.set_speed(72.0)
	return cam


func test_buttons_and_controls_report() -> void:
	var bar: PanelContainer = add(DriveBar.new())
	var seen := []
	bar.play_toggled.connect(func() -> void: seen.append("play"))
	bar.scrubbed.connect(func(f: float) -> void: seen.append(f))
	bar.speed_changed.connect(func(kmh: float) -> void: seen.append(kmh))
	bar.play_button.pressed.emit()
	bar.scrub.value = 0.5
	bar.speed_box.value = 100.0
	check(seen == ["play", 0.5, 100.0], "reported %s" % [seen])


func test_the_bar_has_no_exit_button() -> void:
	var bar: PanelContainer = add(DriveBar.new())
	check(not "exit_button" in bar and not bar.has_signal("exit_requested"), "exit is the wheel button and Esc")


func test_show_state_follows_the_camera_without_reporting() -> void:
	var bar: PanelContainer = add(DriveBar.new())
	var seen := []
	bar.scrubbed.connect(func(f: float) -> void: seen.append(f))
	bar.speed_changed.connect(func(kmh: float) -> void: seen.append(kmh))
	bar.show_state(_camera())
	check(seen.is_empty(), "no report")
	check(bar.play_button.text == DriveBar.PAUSE_TEXT, "pause shows while playing")
	check_near(bar.scrub.value, 0.25, "scrub")
	check_near(bar.speed_box.value, 72.0, "speed")
	check(bar.position_label.text == "500 m / 2000 m", "position %s" % bar.position_label.text)
	var cam := _camera()
	cam.playing = false
	bar.show_state(cam)
	check(bar.play_button.text == DriveBar.PLAY_TEXT, "play shows while paused")


func test_speed_is_shown_in_the_chosen_units() -> void:
	var bar: PanelContainer = add(DriveBar.new())
	var before: Units.System = Units.current
	Units.current = Units.System.IMPERIAL
	bar.show_state(_camera())
	check_near(bar.speed_box.value, round(72.0 * Units.MPH_PER_KMH), "mph, to the box's whole-unit step")
	check(bar.speed_box.suffix.strip_edges() == "mph", "suffix %s" % bar.speed_box.suffix)
	var seen := []
	bar.speed_changed.connect(func(kmh: float) -> void: seen.append(kmh))
	bar.speed_box.value = 62.0
	check_near(seen[0], 62.0 / Units.MPH_PER_KMH, "reported in km/h")
	Units.current = before

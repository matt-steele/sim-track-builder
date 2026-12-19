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


## Two routes' menu entries, as the session lists them.
const KINDS := [{"id": "race", "label": "Racing line"}, {"id": "pit", "label": "Pit lane"}]
## A pit lane's markers: its entry, two boxes and its exit.
const MARKERS := [
	{"s": 0.0, "kind": "pit_entry", "label": "Entry", "pit": true},
	{"s": 100.0, "kind": "box", "label": "1", "pit": true},
	{"s": 200.0, "kind": "box", "label": "2", "pit": true},
	{"s": 300.0, "kind": "pit_exit", "label": "Exit", "pit": true},
]


func test_the_route_menu_lists_routes_and_reports_a_choice() -> void:
	var bar: PanelContainer = add(DriveBar.new())
	check(not bar.path_menu.visible, "hidden until routes are shown")
	bar.show_paths([KINDS[0]], "race")
	check(not bar.path_menu.visible, "one route needs no menu")
	bar.show_paths(KINDS, "pit")
	check(bar.path_menu.visible and bar.path_title.visible and bar.path_menu.item_count == 2, "two routes")
	check(bar.path_menu.selected == 1, "the current route is selected")
	var seen := []
	bar.path_selected.connect(func(id: String) -> void: seen.append(id))
	bar.path_menu.item_selected.emit(0)
	check(seen == ["race"], "reported by id: %s" % [seen])


func test_markers_show_on_the_bar_and_boxes_enable_the_jump_buttons() -> void:
	var bar: PanelContainer = add(DriveBar.new())
	bar.show_markers(MARKERS, 300.0)
	check(bar.ticks.markers.size() == 4 and bar.ticks.length == 300.0, "ticks take the markers")
	check(bar.prev_box.visible and bar.next_box.visible, "box buttons show")
	var seen := []
	bar.box_jumped.connect(func(forward: bool) -> void: seen.append(forward))
	bar.next_box.pressed.emit()
	bar.prev_box.pressed.emit()
	check(seen == [true, false], "box jumps reported: %s" % [seen])
	bar.show_markers([MARKERS[0]], 300.0)
	check(not bar.next_box.visible, "no boxes, no buttons")

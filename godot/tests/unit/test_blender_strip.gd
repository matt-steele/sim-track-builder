## Unit tests for ui/shell/blender_strip.gd.
extends "res://tests/unit_test.gd"

const BlenderStatus := preload("res://ui/shell/blender_status.gd")
const BlenderStrip := preload("res://ui/shell/blender_strip.gd")


## A status in `state` that can be downloaded.
func _status(state: int) -> RefCounted:
	var status: RefCounted = BlenderStatus.new()
	status.state = state
	status.version = "5.2.6"
	status.series = "5.2"
	status.pinned_version = "5.2.6"
	status.downloadable = true
	return status


func test_a_ready_strip_has_no_button_or_bar() -> void:
	var strip: PanelContainer = add(BlenderStrip.new())
	strip.show_status(_status(BlenderStatus.State.READY))
	check(strip.heading.text == "Blender 5.2.6 ready", strip.heading.text)
	check(not strip.button.visible and not strip.bar.visible, "nothing to press")
	check(strip.heading.get_theme_color("font_color") == BlenderStrip.DOT_READY, "green")


func test_a_missing_blender_shows_the_download_button() -> void:
	var strip: PanelContainer = add(BlenderStrip.new())
	strip.show_status(_status(BlenderStatus.State.NOT_INSTALLED))
	check(strip.button.visible and strip.button.text.begins_with("Download Blender 5.2.6"), strip.button.text)
	check(strip.heading.get_theme_color("font_color") == BlenderStrip.DOT_FIX, "amber")


func test_a_download_shows_its_bar_and_cancel() -> void:
	var strip: PanelContainer = add(BlenderStrip.new())
	var status := _status(BlenderStatus.State.DOWNLOADING)
	status.fraction = 0.5
	strip.show_status(status)
	check(strip.bar.visible and is_equal_approx(strip.bar.value, strip.bar.max_value * 0.5), "half")
	check(strip.button.text == BlenderStatus.CANCEL_TEXT, "cancel")
	check(strip.heading.get_theme_color("font_color") == BlenderStrip.DOT_BUSY, "blue")


func test_an_unfixable_state_is_red_with_no_button() -> void:
	var strip: PanelContainer = add(BlenderStrip.new())
	var status := _status(BlenderStatus.State.UNAVAILABLE)
	status.downloadable = false
	status.message = "no build"
	strip.show_status(status)
	check(not strip.button.visible and strip.detail.text == "no build", "text only")
	check(strip.heading.get_theme_color("font_color") == BlenderStrip.DOT_BAD, "red")


func test_the_button_reports_whether_it_is_cancel() -> void:
	var strip: PanelContainer = add(BlenderStrip.new())
	var seen := []
	strip.action_pressed.connect(func(downloading: bool) -> void: seen.append(downloading))
	strip.show_status(_status(BlenderStatus.State.NOT_INSTALLED))
	strip.button.pressed.emit()
	strip.show_status(_status(BlenderStatus.State.DOWNLOADING))
	strip.button.pressed.emit()
	check(seen == [false, true], "%s" % [seen])

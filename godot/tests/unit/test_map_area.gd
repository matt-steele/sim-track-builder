## Unit tests for ui/map_area.gd.
extends "res://tests/unit_test.gd"

const MapArea := preload("res://ui/map_area.gd")
const Helpers := preload("res://tests/helpers.gd")


## A map area round a plain control standing in for the map.
func _area() -> VBoxContainer:
	var area: VBoxContainer = MapArea.new()
	area.setup(Control.new())
	return add(area)


func test_setup_adds_the_switch_and_both_views() -> void:
	var area := _area()
	check(area.get_child_count() == 4, "switch row and three views")
	check(area.map.get_parent() == area and area.preview.get_parent() == area and area.elevation.get_parent() == area, "views")
	check(area.map_button.button_group == area.preview_button.button_group, "one group")
	check(area.elevation_button.button_group == area.map_button.button_group, "elevation in the group")
	check(area.elevation_button.text == MapArea.LABELS[MapArea.View.ELEVATION], "label")


func test_switch_row_buttons_toggle_the_views() -> void:
	var area := _area()
	area.preview_button.pressed.emit()
	check(area.preview.visible and not area.map.visible, "preview not shown")
	area.elevation_button.pressed.emit()
	check(area.elevation.visible and not area.preview.visible and not area.map.visible, "elevation not shown")
	check(area.current == MapArea.View.ELEVATION, "current")
	area.map_button.pressed.emit()
	check(area.map.visible and not area.preview.visible and not area.elevation.visible, "map not shown")


func test_show_preview_starts_on_the_map_and_presses_the_right_button() -> void:
	var area := _area()
	check(area.map.visible and area.map_button.button_pressed, "starts on the map")
	area.show_preview(true)
	check(area.preview_button.button_pressed and not area.map_button.button_pressed, "buttons")
	check(area.views().size() == 3 and area.buttons().size() == 3, "three views")


func test_show_session_reaches_the_preview() -> void:
	var area := _area()
	var s := Helpers.stadium()
	area.show_session(s)
	check(area.preview._session == s and area.preview._dirty, "hidden preview waits")
	check(area.elevation._session == s and area.elevation._dirty, "hidden elevation view waits")
	area.show_view(MapArea.View.ELEVATION)
	check(not area.elevation._dirty and area.elevation._data["spans"].size() == 4, "elevation view drawn when shown")
	area.show_preview(true)
	check(not area.preview._dirty and area.preview.tiles.size() > 0, "drawn when shown")

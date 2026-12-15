## Unit tests for ui/map_area.gd.
extends "res://tests/unit_test.gd"

const MapArea := preload("res://ui/map_area.gd")
const Helpers := preload("res://tests/helpers.gd")


## A map area round a plain control standing in for the map.
func _area() -> VBoxContainer:
	var area: VBoxContainer = MapArea.new()
	area.setup(Control.new())
	return add(area)


func test_setup_adds_the_three_views() -> void:
	var area := _area()
	check(area.get_child_count() == 3, "three views")
	check(area.map.get_parent() == area and area.preview.get_parent() == area and area.elevation.get_parent() == area, "views")
	check(area.views().size() == 3 and MapArea.LABELS.size() == 3, "labels")


func test_show_view_toggles_the_views_and_reports_the_change() -> void:
	var area := _area()
	var seen := []
	area.view_changed.connect(func(which: int) -> void: seen.append(which))
	check(area.map.visible and area.current == MapArea.View.MAP, "starts on the map")
	area.show_preview(true)
	check(area.preview.visible and not area.map.visible, "preview not shown")
	area.show_view(MapArea.View.ELEVATION)
	check(area.elevation.visible and not area.preview.visible and not area.map.visible, "elevation not shown")
	check(area.current == MapArea.View.ELEVATION, "current")
	area.show_preview(false)
	check(area.map.visible and not area.preview.visible and not area.elevation.visible, "map not shown")
	check(seen == [MapArea.View.PREVIEW, MapArea.View.ELEVATION, MapArea.View.MAP], "reported %s" % [seen])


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

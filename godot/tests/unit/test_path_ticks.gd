## Unit tests for ui/preview3d/path_ticks.gd.
extends "res://tests/unit_test.gd"

const PathTicks := preload("res://ui/preview3d/path_ticks.gd")


## Ticks for markers at the given distances along a 1000 m route.
func _ticks(distances: Array) -> Control:
	var ticks: Control = add(PathTicks.new())
	var markers := []
	for s: float in distances:
		markers.append({"s": s, "kind": "box", "label": str(markers.size() + 1), "pit": true})
	ticks.set_markers(markers, 1000.0)
	return ticks


func test_ticks_sit_across_the_strip_inside_the_end_insets() -> void:
	var ticks := _ticks([])
	check_near(ticks.x_for(0.0, 500.0), PathTicks.END_INSET_PX, "start")
	check_near(ticks.x_for(1000.0, 500.0), 500.0 - PathTicks.END_INSET_PX, "end")
	check_near(ticks.x_for(500.0, 500.0), 250.0, "middle")
	check_near(ticks.x_for(5000.0, 500.0), 500.0 - PathTicks.END_INSET_PX, "held to the end")
	ticks.length = 0.0
	check_near(ticks.x_for(10.0, 500.0), PathTicks.END_INSET_PX, "no length, no span")


func test_crowded_labels_are_thinned() -> void:
	var ticks := _ticks([0.0, 10.0, 20.0, 500.0, 1000.0])
	var shown: Array = ticks.labelled(400.0)
	check(shown == [0, 3, 4], "close labels drop out: %s" % [shown])
	check(_ticks([0.0, 500.0]).labelled(400.0) == [0, 1], "spaced labels all show")


func test_the_strip_has_a_height_and_ignores_the_mouse() -> void:
	var ticks := _ticks([0.0, 500.0])
	check(ticks.custom_minimum_size.y == PathTicks.STRIP_HEIGHT_PX, "height")
	check(ticks.mouse_filter == Control.MOUSE_FILTER_IGNORE, "clicks pass to the scrub bar")


func test_markers_are_coloured_by_what_they_mark() -> void:
	var ticks := _ticks([])
	check(ticks.colour_for({"kind": "box", "pit": true}) == PathTicks.PIT_COLOUR, "pit")
	check(ticks.colour_for({"kind": "sector", "pit": false}) == PathTicks.SECTOR_COLOUR, "sector")
	check(ticks.colour_for({"kind": "corner", "pit": false}) == PathTicks.CORNER_COLOUR, "corner")
	check(ticks.colour_for({"kind": "start", "pit": false}) == PathTicks.OTHER_COLOUR, "start")

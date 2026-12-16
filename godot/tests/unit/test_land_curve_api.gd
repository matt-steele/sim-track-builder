## Unit tests for the terrain curve calls on TrackSession (land_curve_api.rs).
extends "res://tests/unit_test.gd"

const Helpers := preload("res://tests/helpers.gd")


## The stadium with one curve from map (0, -100) east to (100, -100); returns the session.
func _drawn() -> TrackSession:
	var s := Helpers.stadium()
	var started: Dictionary = s.add_land_curve_at(Vector2(0, -100))
	check(started["error"] == "" and started["id"] != "", "curve not started")
	check(s.insert_land_curve_point(started["id"], 1, Vector2(100, -100)) == "", "point not added")
	return s


func test_limits_come_from_the_core() -> void:
	var limits: Dictionary = TrackSession.land_curve_limits()
	check(limits["max_top"] > 0.0, "flat top limit")
	check(limits["min_falloff"] > 0.0 and limits["max_falloff"] > limits["min_falloff"], "falloff limits")


func test_curves_are_listed_with_their_line() -> void:
	var s := _drawn()
	var curves: Array = s.land_curves()
	check(curves.size() == 1, "count")
	var c: Dictionary = curves[0]
	check(c["number"] == 1 and c["points"].size() == 2 and c["heights"].size() == 2, "points")
	check(c["line"].size() > 10 and c["line"][0] == Vector2(0, -100), "line")
	check(c["top_width"] >= 0.0 and c["falloff"] > 0.0, "widths")


func test_points_and_lines_are_picked() -> void:
	var s := _drawn()
	var id: String = s.land_curves()[0]["id"]
	var point: Dictionary = s.land_curve_point_at(Vector2(99, -100), 3.0)
	check(point["id"] == id and point["index"] == 1, "point")
	var line: Dictionary = s.land_curve_line_at(Vector2(50, -101), 3.0)
	check(line["id"] == id and line["index"] == 1, "line")
	var none: Dictionary = s.land_curve_point_at(Vector2(50, 300), 3.0)
	check(none["id"] == "" and none["index"] == -1, "none")


func test_edits_report_and_refuse() -> void:
	var s := _drawn()
	var id: String = s.land_curves()[0]["id"]
	check(s.move_land_curve_point(id, 1, Vector2(120, -90)) == "", "move")
	check(s.set_land_curve_height(id, 1, -4.0) == "", "height")
	check(s.set_land_curve_shape(id, 10.0, 60.0) == "", "shape")
	var c: Dictionary = s.land_curves()[0]
	check(c["points"][1] == Vector2(120, -90) and c["heights"][1] == -4.0, "point edits")
	check(c["top_width"] == 10.0 and c["falloff"] == 60.0, "shape edits")
	check(s.remove_land_curve_point(id, -1) != "", "negative index accepted")
	check(s.insert_land_curve_point(id, -1, Vector2(0, 0)) != "", "negative insert accepted")
	check(s.remove_land_curve_point(id, 1) == "", "remove point")
	check(s.add_land_curve_at(Vector2(1e9, 0))["error"] != "", "far start accepted")
	check(s.remove_land_curve(id) == "" and s.land_curves().is_empty(), "remove curve")
	check(s.remove_land_curve(id) != "", "removed twice")

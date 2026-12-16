## Unit tests for ui/runoff_curve_tool.gd.
extends "res://tests/unit_test.gd"

const CurveTool := preload("res://ui/runoff_curve_tool.gd")
const Helpers := preload("res://tests/helpers.gd")


func test_begin_collects_clicks_and_cancel_forgets_them() -> void:
	var tool := CurveTool.new()
	check(not tool.active(), "starts idle")
	tool.begin("gravel")
	check(tool.active() and tool.surface == "gravel" and tool.points.is_empty(), "begun")
	tool.add_point(Vector2(1, 2))
	tool.add_point(Vector2(3, 4))
	check(TrackSession.runoff_curve_min_clicks() == 2, "the core's minimum")
	check(tool.points.size() == 2 and tool.can_make(), "two clicks can be made")
	tool.undo_point()
	check(tool.points.size() == 1 and not tool.can_make(), "undo drops the last click")
	tool.cancel()
	check(not tool.active() and tool.points.is_empty() and not tool.can_make(), "cancelled")


func test_undo_with_no_clicks_does_nothing() -> void:
	var tool := CurveTool.new()
	tool.begin("sand")
	tool.undo_point()
	check(tool.points.is_empty(), "still empty")


func test_make_adds_the_area_and_stops() -> void:
	var session := Helpers.stadium()
	var tool := CurveTool.new()
	tool.begin("gravel")
	for along in [100.0, 130.0, 170.0, 200.0]:
		tool.add_point(Helpers.beside_left(session, along, 8.0))
	var result: Dictionary = tool.make(session)
	check(result["error"] == "" and result["id"] == "a1", "area made: %s" % result)
	check(not tool.active(), "stopped")
	check(session.runoff_views()[0]["surface"] == "gravel", "surface")


func test_a_refused_curve_reports_and_stops() -> void:
	var session := Helpers.stadium()
	var tool := CurveTool.new()
	tool.begin("sand")
	tool.add_point(Helpers.beside_left(session, 100.0, 8.0))
	var result: Dictionary = tool.make(session)
	check(result["error"] != "", "a single click is refused")
	check(not tool.active(), "stops after a refusal")

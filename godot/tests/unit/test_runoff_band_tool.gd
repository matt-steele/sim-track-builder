## Unit tests for ui/runoff_band_tool.gd.
extends "res://tests/unit_test.gd"

const BandTool := preload("res://ui/runoff_band_tool.gd")
const Helpers := preload("res://tests/helpers.gd")


func test_begin_and_cancel() -> void:
	var tool := BandTool.new()
	check(not tool.active(), "starts idle")
	tool.begin("grass", 5.0)
	check(tool.active() and tool.surface == "grass" and tool.width_m == 5.0, "begun")
	check(not tool.has_start, "no click yet")
	tool.cancel()
	check(not tool.active() and not tool.has_start, "cancelled")


func test_the_first_click_waits_and_the_second_adds_the_band() -> void:
	var session := Helpers.stadium()
	var tool := BandTool.new()
	tool.begin("gravel", 4.0)
	var first: Dictionary = tool.click(session, Helpers.beside_left(session, 100.0, 2.0))
	check(first["id"] == "" and first["error"] == "", "first click adds nothing")
	check(tool.has_start and tool.active(), "waits for the end")
	check(session.runoff_views().is_empty(), "nothing added yet")
	var second: Dictionary = tool.click(session, Helpers.beside_left(session, 200.0, 2.0))
	check(second["error"] == "" and second["id"] == "a1", "band added: %s" % second)
	check(not tool.active(), "done")
	check(session.runoff_views()[0]["surface"] == "gravel", "surface")


func test_a_refused_band_reports_and_stops() -> void:
	var session := Helpers.stadium()
	var tool := BandTool.new()
	tool.begin("sand", 4.0)
	var at := Helpers.beside_left(session, 100.0, 2.0)
	tool.click(session, at)
	var result: Dictionary = tool.click(session, at)
	check(result["error"] != "", "too short a band is refused")
	check(not tool.active(), "stops after a refusal")

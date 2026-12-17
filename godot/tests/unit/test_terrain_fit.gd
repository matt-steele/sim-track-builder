## Unit tests for ui/terrain_fit.gd.
extends "res://tests/unit_test.gd"

const TerrainFit := preload("res://ui/terrain_fit.gd")
const PanelScript := preload("res://ui/panel.gd")
const Helpers := preload("res://tests/helpers.gd")


## A section on the stadium, with the outcomes of its edits collected in `errors`.
func _section(errors: Array[String]) -> VBoxContainer:
	var section: VBoxContainer = add(TerrainFit.new())
	section.build(Helpers.stadium(), Callable(PanelScript, "heading"))
	section.edit_done.connect(func(e: String) -> void: errors.append(e))
	section.refresh()
	return section


func test_an_unfitted_track_shows_the_core_defaults_and_no_way_back() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	var defaults: Dictionary = TrackSession.fit_limits()["defaults"]
	check(is_equal_approx(section.band_spin.metric_value(), defaults["band"]), "band")
	check(is_equal_approx(section.grade_spin.metric_value(), defaults["grade"] * 100.0), "grade")
	check(is_equal_approx(section.hold_spin.metric_value(), 7.5), "hold is 25 ft")
	check(is_equal_approx(section.falloff_spin.metric_value(), 7.5), "falloff is 25 ft")
	check(not section.fitted() and not section.plain_button.visible, "fitted")
	check(section.status.text == TerrainFit.OFF_TEXT, "status")


func test_fitting_makes_points_and_turns_the_land_shape_on() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	section.hold_spin.show_metric(10.0)
	section.falloff_spin.show_metric(5.0)
	check(section.fit(), "refused: %s" % [errors])
	check(errors == [""], "errors")
	var shape: Dictionary = section.session.land_shape()
	check(shape["on"] and is_equal_approx(shape["hold"], 10.0) and is_equal_approx(shape["falloff"], 5.0), "shape")
	check(section.session.elevation_points().size() >= 2, "points")
	section.refresh()
	check(section.fitted() and section.plain_button.visible, "state")
	check(section.status.text == TerrainFit.ON_TEXT, "status")


func test_after_a_fit_the_hold_and_falloff_boxes_change_the_land_at_once() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	section.fit()
	section.hold_spin.show_metric(3.0)
	section.hold_spin.value_changed.emit(section.hold_spin.value)
	check(is_equal_approx(section.session.land_shape()["hold"], 3.0), "hold")
	check(errors.back() == "", "error")
	# Before a fit the boxes only prepare the next one.
	var other: VBoxContainer = _section(errors)
	other.hold_spin.value_changed.emit(other.hold_spin.value)
	check(not other.session.land_shape()["on"], "turned on by a box")


func test_going_back_to_the_plain_falloff_keeps_the_points() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	section.fit()
	var count: int = section.session.elevation_points().size()
	check(section.go_plain(), "refused")
	check(not section.session.land_shape()["on"], "still on")
	check(section.session.elevation_points().size() == count, "points lost")


func test_a_bad_setting_is_refused_and_reported() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	# The box stops at 1 %, so open it up to reach a value the core refuses.
	section.grade_spin.min_value = 0.0
	section.grade_spin.set_value_no_signal(0.0)
	check(not section.fit(), "accepted")
	check(errors.size() == 1 and errors[0] != "", "no message")
	check(section.session.elevation_points().is_empty(), "points made")


func test_replace_all_drops_the_users_own_points() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	section.fit()
	var id: String = section.session.elevation_points()[0]["id"]
	section.session.set_elevation_height(id, "both", 9.0)
	section.fit()
	check(section.status.text.begins_with(TerrainFit.DONE_TEXT % [section.session.elevation_points().size() - 1, 1]), "kept text: %s" % section.status.text)
	# The 9 m point the user set is far above the flat ground, so the report names it.
	check(section.status.text.contains("steeper"), "no steep report")
	section.replace_check.button_pressed = true
	section.fit()
	check(section.status.text.begins_with(TerrainFit.REPLACED_TEXT % section.session.elevation_points().size()), "replaced text")


func test_steep_stretches_are_named_after_a_fit() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	# A grade limit the core allows but the validator warns about: the stadium is flat, so
	# nothing is steep, and the status says nothing about steepness.
	section.fit()
	check(not section.status.text.contains("steeper"), "steep reported on flat ground")
	check(TrackSession.fit_limits()["report_grade"] > 0.0, "no report grade")

## Unit tests for ui/elevation_shape.gd.
extends "res://tests/unit_test.gd"

const ElevationShape := preload("res://ui/elevation_shape.gd")
const Helpers := preload("res://tests/helpers.gd")


## A section on a stadium whose road was fitted, with its first point selected.
func _section(errors: Array[String]) -> VBoxContainer:
	var section: VBoxContainer = add(ElevationShape.new())
	var s := Helpers.stadium()
	s.fit_to_terrain(0.5, 0.12, 7.5, 7.5, false)
	section.build(s)
	section.edit_done.connect(func(e: String) -> void: errors.append(e))
	section.show_point(s.elevation_points()[0], s.land_shape())
	return section


func test_it_is_hidden_until_the_road_is_fitted_and_a_point_is_selected() -> void:
	var section: VBoxContainer = add(ElevationShape.new())
	var s := Helpers.stadium()
	section.build(s)
	check(not section.visible, "visible at start")
	section.show_point({}, s.land_shape())
	check(not section.visible, "visible with nothing selected")
	s.fit_to_terrain(0.5, 0.12, 7.5, 7.5, false)
	var view: Dictionary = s.elevation_points()[0]
	section.show_point(view, {"on": false, "hold": 7.5, "falloff": 7.5})
	check(not section.visible, "visible before a fit")
	section.show_point(view, s.land_shape())
	check(section.visible and section.point_id == view["id"], "hidden after a fit")


func test_a_point_uses_the_default_until_given_its_own() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	check(not section.own_check.button_pressed and not section.hold_spin.editable, "own by default")
	check(is_equal_approx(section.hold_spin.metric_value(), 7.5), "default hold shown")
	section.own_check.button_pressed = true
	var view: Dictionary = section.session.elevation_points()[0]
	check(view["own_shape"] and is_equal_approx(view["hold"], 7.5), "own not saved: %s" % [view])
	section.show_point(view, section.session.land_shape())
	check(section.hold_spin.editable, "greyed out while own")


func test_own_distances_are_set_in_the_cores_units_and_cleared() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	section.own_check.set_pressed_no_signal(true)
	section.hold_spin.show_metric(20.0)
	section.falloff_spin.show_metric(4.0)
	check(section.apply(), "refused: %s" % [errors])
	var view: Dictionary = section.session.elevation_points()[0]
	check(is_equal_approx(view["hold"], 20.0) and is_equal_approx(view["falloff"], 4.0), "values")
	section.own_check.button_pressed = false
	check(not section.session.elevation_points()[0]["own_shape"], "not cleared")


func test_nothing_selected_changes_nothing() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	section.show_point({}, section.session.land_shape())
	check(not section.apply() and errors.is_empty(), "applied")


func test_a_point_can_be_shown_by_its_id() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	var id: String = section.session.elevation_points()[1]["id"]
	section.show_point(id, section.session.land_shape())
	check(section.point_id == id, "id")
	section.show_point("h99", section.session.land_shape())
	check(not section.visible, "unknown id shown")

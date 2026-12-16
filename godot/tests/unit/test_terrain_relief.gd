## Unit tests for ui/terrain_relief.gd.
extends "res://tests/unit_test.gd"

const TerrainRelief := preload("res://ui/terrain_relief.gd")
const PanelScript := preload("res://ui/panel.gd")
const Helpers := preload("res://tests/helpers.gd")


## A section on the stadium, with the outcomes of its edits collected in `errors`.
func _section(errors: Array[String]) -> VBoxContainer:
	var section: VBoxContainer = add(TerrainRelief.new())
	section.build(Helpers.stadium(), Callable(PanelScript, "heading"))
	section.edit_done.connect(func(e: String) -> void: errors.append(e))
	section.refresh()
	return section


func test_a_plain_track_has_no_relief_and_greyed_out_settings() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	check(not section.toggle.button_pressed, "on")
	check(not section.height_spin.editable and section.new_seed_button.disabled, "editable while off")
	var defaults: Dictionary = TrackSession.relief_limits()["defaults"]
	check(is_equal_approx(section.height_spin.metric_value(), defaults["height"]), "height")
	check(int(section.seed_spin.value) == defaults["seed"], "seed")


func test_turning_on_applies_the_defaults_and_off_removes_them() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	section.toggle.button_pressed = true
	var relief: Dictionary = section.session.relief()
	check(relief["on"] and errors == [""], "not on: %s" % [errors])
	section.refresh()
	check(section.height_spin.editable and not section.new_seed_button.disabled, "greyed out while on")
	section.toggle.button_pressed = false
	check(not section.session.relief()["on"], "still on")


func test_settings_are_applied_in_the_cores_units() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	section.toggle.button_pressed = true
	section.height_spin.show_metric(30.0)
	section.feature_spin.show_metric(250.0)
	section.roughness_spin.show_metric(70.0)
	section.seed_spin.set_value_no_signal(42)
	check(section.apply(), "refused: %s" % [errors])
	var relief: Dictionary = section.session.relief()
	check(relief["seed"] == 42 and is_equal_approx(relief["height"], 30.0), "seed or height")
	check(is_equal_approx(relief["feature"], 250.0) and is_equal_approx(relief["roughness"], 0.7), "size or roughness")
	section.refresh()
	check(is_equal_approx(section.roughness_spin.metric_value(), 70.0), "roughness shown")


func test_a_new_seed_is_different_and_in_range() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	section.toggle.button_pressed = true
	var old: int = section.session.relief()["seed"]
	check(section.roll_seed(), "refused")
	var rolled: int = section.session.relief()["seed"]
	check(rolled != old and rolled >= 0 and rolled <= TrackSession.relief_limits()["max_seed"], "seed %d" % rolled)


func test_the_core_refuses_a_bad_seed() -> void:
	var section := _section([])
	var error: String = section.session.set_relief(true, -1, 10.0, 300.0, 0.5)
	check(error.contains("seed"), "accepted: " + error)
	check(not section.session.relief()["on"], "turned on")


func test_too_steep_settings_are_refused_and_the_boxes_restored() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	section.toggle.button_pressed = true
	var limits: Dictionary = TrackSession.relief_limits()
	section.feature_spin.show_metric(limits["min_feature"])
	section.height_spin.show_metric(limits["max_height"])
	check(not section.apply() and errors[-1].contains("steep"), "accepted: %s" % [errors])
	var kept: Dictionary = section.session.relief()
	check(is_equal_approx(section.height_spin.metric_value(), kept["height"]), "box not restored")

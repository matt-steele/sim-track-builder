## Unit tests for ui/unit_spin.gd.
extends "res://tests/unit_test.gd"

const UnitSpin := preload("res://ui/unit_spin.gd")
const Units := preload("res://ui/units.gd")


func _spin() -> SpinBox:
	var spin: SpinBox = add(UnitSpin.new())
	spin.set_metric_range(0.0, 3.0, 0.05)
	return spin


func test_metric_shows_metres_unchanged() -> void:
	Units.current = Units.System.METRIC
	var spin := _spin()
	spin.show_metric(1.2)
	check_near(spin.value, 1.2, "value")
	check(spin.suffix == "m" and spin.max_value == 3.0 and spin.step == 0.05, "range")


func test_imperial_shows_feet_and_reports_metres() -> void:
	Units.current = Units.System.IMPERIAL
	var spin := _spin()
	spin.show_metric(1.2)
	check_near(spin.value, 3.9, "feet", 0.05)
	check(spin.suffix == "ft" and spin.step == 0.1, "suffix and step")
	var seen := []
	spin.metric_changed.connect(func(v: float) -> void: seen.append(v))
	spin.value = 5.0
	check(seen.size() == 1, "not reported")
	check_near(seen[0], 1.524, "metres back", 1e-3)
	Units.current = Units.System.METRIC


func test_a_units_change_applies_at_the_next_show() -> void:
	Units.current = Units.System.METRIC
	var spin := _spin()
	spin.show_metric(2.0)
	Units.current = Units.System.IMPERIAL
	spin.show_metric(2.0)
	check(spin.suffix == "ft" and spin.max_value > 9.8, "range not converted")
	check_near(spin.metric_value(), 2.0, "value", 0.02)
	Units.current = Units.System.METRIC


func test_switching_units_never_reports_a_change() -> void:
	Units.current = Units.System.IMPERIAL
	var spin := _spin()
	spin.show_metric(2.9)
	var seen := []
	spin.metric_changed.connect(func(v: float) -> void: seen.append(v))
	Units.current = Units.System.METRIC
	spin.show_metric(2.9)
	check(seen.is_empty(), "a units switch reported %s" % [seen])
	check_near(spin.value, 2.9, "value", 0.05)

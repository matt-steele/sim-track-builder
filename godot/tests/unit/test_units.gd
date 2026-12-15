## Unit tests for ui/units.gd.
extends "res://tests/unit_test.gd"

const Units := preload("res://ui/units.gd")


func test_system_names_round_trip() -> void:
	check(Units.system_from_name("imperial") == Units.System.IMPERIAL, "imperial")
	check(Units.system_from_name("metric") == Units.System.METRIC, "metric")
	check(Units.system_from_name("furlongs") == Units.System.METRIC, "unknown falls back")
	check(Units.system_name(Units.System.IMPERIAL) == "imperial", "name")


func test_converts_only_known_units_in_imperial() -> void:
	check(Units.converts("m", Units.System.IMPERIAL), "m")
	check(Units.converts(" km/h", Units.System.IMPERIAL), "km/h with space")
	check(not Units.converts("°", Units.System.IMPERIAL), "degrees stay")
	check(not Units.converts("m", Units.System.METRIC), "metric never converts")


func test_label_swaps_the_suffix_and_keeps_spacing() -> void:
	check(Units.label(" m", Units.System.IMPERIAL) == " ft", "spaced")
	check(Units.label("km/h", Units.System.IMPERIAL) == "mph", "speed")
	check(Units.label("%", Units.System.IMPERIAL) == "%", "percent")
	check(Units.label("m", Units.System.METRIC) == "m", "metric")


func test_factor_and_round_trip() -> void:
	check_near(Units.factor("m", Units.System.IMPERIAL), 3.28084, "ft per m", 1e-5)
	check_near(Units.factor("m", Units.System.METRIC), 1.0, "metric")
	check_near(Units.to_display(100.0, "km/h", Units.System.IMPERIAL), 62.1371, "mph", 1e-4)
	check_near(Units.from_display(Units.to_display(7.5, "m", Units.System.IMPERIAL), "m", Units.System.IMPERIAL), 7.5, "round trip")
	check_near(Units.to_display(2.54, "cm", Units.System.IMPERIAL), 1.0, "inch")
	check_near(Units.to_display(1.609344, "km", Units.System.IMPERIAL), 1.0, "mile")


func test_text_formats_with_the_shown_unit() -> void:
	check(Units.text(5.0, "m", Units.System.IMPERIAL) == "16.4 ft", Units.text(5.0, "m", Units.System.IMPERIAL))
	check(Units.text(5.0, "m", Units.System.METRIC, 0) == "5 m", Units.text(5.0, "m", Units.System.METRIC, 0))


func test_length_uses_the_current_units() -> void:
	Units.current = Units.System.IMPERIAL
	check(Units.length(5.0) == "16.4 ft", Units.length(5.0))
	check(Units.length(100.0, 0, "km/h") == "62 mph", Units.length(100.0, 0, "km/h"))
	Units.current = Units.System.METRIC
	check(Units.length(5.0, 0) == "5 m", Units.length(5.0, 0))


func test_nice_step_rounds_to_a_power_of_ten() -> void:
	check_near(Units.nice_step(0.05, "m", Units.System.IMPERIAL), 0.1, "0.05 m")
	check_near(Units.nice_step(0.005, "m", Units.System.IMPERIAL), 0.01, "0.005 m")
	check_near(Units.nice_step(1.0, "m", Units.System.IMPERIAL), 1.0, "1 m")
	check_near(Units.nice_step(0.05, "m", Units.System.METRIC), 0.05, "metric unchanged")
	check_near(Units.nice_step(5.0, "°", Units.System.IMPERIAL), 5.0, "degrees unchanged")


func test_convert_text_rewrites_metric_numbers_only_in_imperial() -> void:
	check(Units.convert_text("Straight · 60 m") == "Straight · 60 m", "metric left alone")
	Units.current = Units.System.IMPERIAL
	check(Units.convert_text("Straight · 60 m") == "Straight · 197 ft", Units.convert_text("Straight · 60 m"))
	check(Units.convert_text("ends 2.5 m apart, 100 km/h") == "ends 8.2 ft apart, 62 mph", Units.convert_text("ends 2.5 m apart, 100 km/h"))
	check(Units.convert_text("R 50 m · left 70°") == "R 164 ft · left 70°", "radius")
	check(Units.convert_text("5 metres of mud") == "5 metres of mud", "words left alone")
	Units.current = Units.System.METRIC

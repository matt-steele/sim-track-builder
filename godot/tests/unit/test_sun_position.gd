## Unit tests for addons/stbg_runtime/loader/sun_position.gd.
extends "res://tests/unit_test.gd"

const Sun := preload("res://addons/stbg_runtime/loader/sun_position.gd")


func test_noon_at_the_equator_is_overhead() -> void:
	var sun := Sun.at(12.0, 0.0)
	check_near(sun["elevation_deg"], 90.0, "overhead")


func test_noon_at_mid_latitude_is_due_south_and_lower() -> void:
	var sun := Sun.at(12.0, 36.5)
	check_near(sun["elevation_deg"], 90.0 - 36.5, "equinox noon elevation")
	check_near(sun["azimuth_deg"], 180.0, "south")


func test_morning_is_east_and_afternoon_is_west() -> void:
	var morning := Sun.at(6.0, 36.5)
	var evening := Sun.at(18.0, 36.5)
	check_near(morning["azimuth_deg"], 90.0, "sunrise east")
	check_near(evening["azimuth_deg"], 270.0, "sunset west")
	check_near(morning["elevation_deg"], 0.0, "horizon at six")


func test_midnight_is_below_the_horizon_and_hours_wrap() -> void:
	check(Sun.at(0.0, 36.5)["elevation_deg"] < 0.0, "night")
	check_near(Sun.at(26.0, 36.5)["elevation_deg"], Sun.at(2.0, 36.5)["elevation_deg"], "wraps")

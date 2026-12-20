## Unit tests for addons/stbg_runtime/loader/atmosphere.gd.
extends "res://tests/unit_test.gd"

const Atmosphere := preload("res://addons/stbg_runtime/loader/atmosphere.gd")


func test_clamp_turbidity_holds_the_range() -> void:
	check_near(Atmosphere.clamp_turbidity(0.0), Atmosphere.MIN_TURBIDITY, "low")
	check_near(Atmosphere.clamp_turbidity(50.0), Atmosphere.MAX_TURBIDITY, "high")
	check_near(Atmosphere.clamp_turbidity(4.0), 4.0, "inside")


func test_distance_to_top_is_the_shell_thickness_straight_up_and_longer_at_the_horizon() -> void:
	var up := Atmosphere.distance_to_top(0.0, 90.0)
	check_near(up, Atmosphere.ATMOSPHERE_RADIUS_M - Atmosphere.PLANET_RADIUS_M, "zenith", 1.0)
	check(Atmosphere.distance_to_top(0.0, 0.0) > up * 10.0, "horizon path is far longer")


func test_ozone_density_peaks_in_its_layer() -> void:
	check_near(Atmosphere.ozone_density(Atmosphere.OZONE_PEAK_M), 1.0, "peak")
	check_near(Atmosphere.ozone_density(0.0), 0.0, "none at the ground")


func test_optical_depth_scatters_blue_most_and_grows_toward_the_horizon() -> void:
	var zenith := Atmosphere.optical_depth(0.0, 90.0, 1.0)
	check(zenith.b > zenith.g and zenith.g > zenith.r, "blue scatters most")
	check(Atmosphere.optical_depth(0.0, 5.0, 1.0).r > zenith.r * 5.0, "low sun goes through more air")
	check(Atmosphere.optical_depth(0.0, 90.0, 8.0).r > zenith.r, "haze adds depth")


func test_sun_transmittance_is_black_below_the_horizon_and_redder_when_low() -> void:
	var night := Atmosphere.sun_transmittance(-10.0)
	check(night.r == 0.0 and night.g == 0.0 and night.b == 0.0, "night")
	var noon := Atmosphere.sun_transmittance(60.0)
	var low := Atmosphere.sun_transmittance(5.0)
	check(noon.g > low.g, "noon brighter")
	check(low.r / low.b > noon.r / noon.b, "low sun redder")


func test_luminance_weights_green_most() -> void:
	check_near(Atmosphere.luminance(Color(1, 1, 1)), 1.0, "white")
	check(Atmosphere.luminance(Color(0, 1, 0)) > Atmosphere.luminance(Color(1, 0, 0)), "green brighter than red")


func test_sun_light_keeps_hue_in_range_and_scales_energy() -> void:
	var noon := Atmosphere.sun_light(60.0)
	var colour: Color = noon["colour"]
	check_near(maxf(colour.r, maxf(colour.g, colour.b)), 1.0, "brightest channel is 1")
	check(noon["energy"] > 0.0, "daylight")
	check_near(Atmosphere.luminance(colour) * noon["energy"], Atmosphere.SUN_ENERGY_TOP * Atmosphere.luminance(Atmosphere.sun_transmittance(60.0)), "keeps the true luminance")
	check_near(Atmosphere.sun_light(60.0, 0.0, Atmosphere.DEFAULT_TURBIDITY, 2.0)["energy"], noon["energy"] * 2.0, "strength scales")
	check_near(Atmosphere.sun_light(-20.0)["energy"], 0.0, "no sun at night")


func test_white_balanced_is_neutral_at_the_reference_sun() -> void:
	var reference := Atmosphere.sun_transmittance(Atmosphere.WHITE_BALANCE_ELEVATION_DEG)
	var balanced := Atmosphere.white_balanced(reference, 0.0, Atmosphere.DEFAULT_TURBIDITY)
	check_near(balanced.r, 1.0, "red")
	check_near(balanced.b, 1.0, "blue")
	var low := Atmosphere.white_balanced(Atmosphere.sun_transmittance(10.0), 0.0, Atmosphere.DEFAULT_TURBIDITY)
	check(low.r > low.b, "a low sun stays warm")

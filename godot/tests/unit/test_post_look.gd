## Unit tests for addons/stbg_runtime/adapter/post_look.gd.
extends "res://tests/unit_test.gd"

const PostLook := preload("res://addons/stbg_runtime/adapter/post_look.gd")


func test_value_returns_the_key_or_the_fallback() -> void:
	check(PostLook.value({"a": 2}, "a", 1) == 2, "set key")
	check(PostLook.value({}, "a", 1) == 1, "fallback")


func test_sun_energy_defaults_and_overrides() -> void:
	check(is_equal_approx(PostLook.sun_energy({}), PostLook.DEFAULT_SUN_ENERGY), "default")
	check(is_equal_approx(PostLook.sun_energy({"sun_energy": 2.5}), 2.5), "override")


func test_apply_tonemap_picks_the_mapper_and_adjustments() -> void:
	var environment := Environment.new()
	PostLook.apply_tonemap(environment, {"tonemap": "agx", "tonemap_white": 6.0, "saturation": 1.2})
	check(environment.tonemap_mode == Environment.TONE_MAPPER_AGX, "agx")
	check(is_equal_approx(environment.tonemap_white, 6.0), "white point")
	check(environment.adjustment_enabled and is_equal_approx(environment.adjustment_saturation, 1.2), "adjustment on")
	PostLook.apply_tonemap(environment, {})
	check(environment.tonemap_mode == Environment.TONE_MAPPER_FILMIC, "default filmic")
	check(not environment.adjustment_enabled, "neutral adjustment is off")
	PostLook.apply_tonemap(environment, {"tonemap": "nonsense"})
	check(environment.tonemap_mode == Environment.TONE_MAPPER_FILMIC, "unknown name falls back")


func test_apply_passes_sets_glow_and_fog_and_skips_unsupported_passes() -> void:
	var environment := Environment.new()
	PostLook.apply_passes(environment, {"glow_intensity": 0.8, "glow_threshold": 1.4, "fog_aerial_perspective": 0.5, "ambient_energy": 0.7, "ssao_intensity": 2.0, "ssr": true, "volumetric_fog_density": 0.02})
	check(environment.glow_enabled and is_equal_approx(environment.glow_intensity, 0.8), "glow")
	check(is_equal_approx(environment.glow_hdr_threshold, 1.4), "glow threshold")
	check(is_equal_approx(environment.fog_aerial_perspective, 0.5), "aerial perspective")
	check(is_equal_approx(environment.fog_sky_affect, PostLook.DEFAULT_FOG_SKY_AFFECT), "fog leaves most of the sky alone")
	check(is_equal_approx(environment.ambient_light_energy, 0.7), "ambient")
	# SSAO, SSR and volumetric fog follow the renderer.
	var forward_plus := RenderingServer.get_current_rendering_method() == "forward_plus"
	check(environment.ssao_enabled == forward_plus, "ssao follows renderer")
	check(environment.ssr_enabled == forward_plus, "ssr follows renderer")
	check(environment.volumetric_fog_enabled == forward_plus, "volumetric fog follows renderer")


func test_apply_passes_defaults_leave_every_pass_off() -> void:
	var environment := Environment.new()
	PostLook.apply_passes(environment, {})
	check(not environment.glow_enabled and not environment.ssao_enabled and not environment.ssr_enabled and not environment.volumetric_fog_enabled, "all off")
	check(is_equal_approx(environment.ambient_light_energy, PostLook.DEFAULT_AMBIENT_ENERGY), "ambient default")


func test_apply_sun_and_apply_set_the_shadow_reach() -> void:
	var sun := DirectionalLight3D.new()
	PostLook.apply_sun(sun, {"shadow_distance_m": 350.0})
	check(is_equal_approx(sun.directional_shadow_max_distance, 350.0), "shadow distance")
	var environment := Environment.new()
	PostLook.apply(environment, sun, {"tonemap": "aces"})
	check(environment.tonemap_mode == Environment.TONE_MAPPER_ACES, "apply runs every part")
	check(is_equal_approx(sun.directional_shadow_max_distance, PostLook.DEFAULT_SHADOW_DISTANCE_M), "shadow default")
	sun.free()


func test_the_costly_passes_default_to_cheap_settings() -> void:
	var environment := Environment.new()
	PostLook.apply_passes(environment, {"volumetric_fog_density": 0.02})
	check(is_equal_approx(environment.volumetric_fog_length, PostLook.DEFAULT_FOG_RANGE_M), "short fog range")
	PostLook.apply_passes(environment, {"volumetric_fog_density": 0.02, "volumetric_fog_range_m": 150.0})
	check(is_equal_approx(environment.volumetric_fog_length, 150.0), "range override")


func test_apply_server_quality_accepts_every_quality_name() -> void:
	for name: String in PostLook.SSAO_QUALITIES:
		PostLook.apply_server_quality({"ssao_quality": name, "ssao_half_res": false, "volumetric_fog_grid": 32})
	PostLook.apply_server_quality({"ssao_quality": "nonsense"})
	check(true, "no error from the rendering server")


func test_apply_colours_sets_the_procedural_sky_and_sun_colours() -> void:
	var environment := Environment.new()
	environment.sky = Sky.new()
	environment.sky.sky_material = ProceduralSkyMaterial.new()
	var sun := DirectionalLight3D.new()
	PostLook.apply_colours(environment, sun, {"sky_top_color": [0.1, 0.5, 0.9], "sun_color": [1.0, 0.8, 0.6], "ground_horizon_color": [0.2, 0.4, 0.5]})
	var sky: ProceduralSkyMaterial = environment.sky.sky_material
	check(sky.sky_top_color.is_equal_approx(Color(0.1, 0.5, 0.9)), "sky top")
	check(sky.ground_bottom_color.is_equal_approx(Color(0.2, 0.4, 0.5)), "ground colours")
	check(sun.light_color.is_equal_approx(Color(1.0, 0.8, 0.6)), "sun colour")
	# Without keys nothing changes, and a panorama sky is left alone.
	var before := sky.sky_horizon_color
	PostLook.apply_colours(environment, sun, {})
	check(sky.sky_horizon_color == before, "unset keys keep the colours")
	environment.sky.sky_material = PanoramaSkyMaterial.new()
	PostLook.apply_colours(environment, sun, {"sky_top_color": [1, 0, 0]})
	check(environment.sky.sky_material is PanoramaSkyMaterial, "panorama untouched")
	sun.free()

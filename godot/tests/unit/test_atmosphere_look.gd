## Unit tests for addons/stbg_runtime/features/atmosphere_look.gd.
extends "res://tests/unit_test.gd"

const AtmosphereLook := preload("res://addons/stbg_runtime/features/atmosphere_look.gd")
const Atmosphere := preload("res://addons/stbg_runtime/loader/atmosphere.gd")


func test_wanted_unless_the_gradient_sky_is_named() -> void:
	check(AtmosphereLook.wanted({}), "default")
	check(not AtmosphereLook.wanted({"sky_model": "gradient"}), "gradient")


func test_turbidity_defaults_and_clamps() -> void:
	check_near(AtmosphereLook.turbidity({}), Atmosphere.DEFAULT_TURBIDITY, "default")
	check_near(AtmosphereLook.turbidity({"turbidity": 99.0}), Atmosphere.MAX_TURBIDITY, "clamped")


func test_fog_density_follows_visibility() -> void:
	check_near(AtmosphereLook.fog_density({"visibility_km": 3.912}), 0.001, "koschmieder", 1e-6)
	check(AtmosphereLook.fog_density({"visibility_km": 5.0}) > AtmosphereLook.fog_density({}), "shorter visibility is thicker")


func test_make_sky_material_copies_the_constants_and_haze() -> void:
	var material := AtmosphereLook.make_sky_material({"turbidity": 5.0, "sky_cloud_cover": 0.6})
	check(material.shader.resource_path == AtmosphereLook.SKY_SHADER_PATH, "shader")
	check_near(material.get_shader_parameter("turbidity"), 5.0, "turbidity")
	check_near(material.get_shader_parameter("cloud_cover"), 0.6, "clouds")
	check_near(material.get_shader_parameter("sun_energy_top"), Atmosphere.SUN_ENERGY_TOP, "sun energy")
	var beta: Vector3 = material.get_shader_parameter("rayleigh_beta")
	check_near(beta.z, Atmosphere.RAYLEIGH_BETA.b, "rayleigh as a vector", 1e-9)


func test_apply_environment_sets_sky_ambient_and_haze() -> void:
	var environment := Environment.new()
	AtmosphereLook.apply_environment(environment, {})
	check(environment.sky != null and environment.sky.sky_material is ShaderMaterial, "sky shader")
	check(environment.ambient_light_source == Environment.AMBIENT_SOURCE_SKY, "sky ambient")
	check(environment.fog_enabled and is_equal_approx(environment.fog_aerial_perspective, AtmosphereLook.FOG_AERIAL_PERSPECTIVE), "aerial haze")
	check_near(environment.fog_density, AtmosphereLook.fog_density({}), "fog density", 1e-7)


func test_apply_bloom_glows_only_the_brightest_light() -> void:
	var environment := Environment.new()
	AtmosphereLook.apply_bloom(environment, {})
	check(environment.glow_enabled and environment.glow_blend_mode == Environment.GLOW_BLEND_MODE_ADDITIVE, "additive glow")
	check_near(environment.glow_hdr_threshold, AtmosphereLook.DEFAULT_BLOOM_THRESHOLD, "threshold")
	check_near(environment.get_glow_level(4), AtmosphereLook.BLOOM_LEVELS[4], "wide level")
	AtmosphereLook.apply_bloom(environment, {"sun_bloom": 0.0, "sun_bloom_threshold": 5.0})
	check(not environment.glow_enabled, "off at zero")
	check_near(environment.glow_hdr_threshold, 5.0, "threshold from post")


func test_apply_sun_light_follows_elevation() -> void:
	var sun := DirectionalLight3D.new()
	AtmosphereLook.apply_sun_light(sun, 40.0, {})
	check(sun.visible and sun.light_energy > 0.0, "day")
	AtmosphereLook.apply_sun_light(sun, -30.0, {})
	check(not sun.visible, "night hides the sun")
	sun.free()


func test_apply_shadows_uses_four_blended_splits() -> void:
	var sun := DirectionalLight3D.new()
	AtmosphereLook.apply_shadows(sun, {"shadow_distance_m": 300.0})
	check(sun.directional_shadow_mode == DirectionalLight3D.SHADOW_PARALLEL_4_SPLITS, "4 splits")
	check(sun.directional_shadow_blend_splits, "blended")
	check_near(sun.directional_shadow_max_distance, 300.0, "reach")
	sun.free()

## Unit tests for addons/stbg_runtime/features/ground_look_feature.gd.
extends "res://tests/unit_test.gd"

const Feature := preload("res://addons/stbg_runtime/features/ground_look_feature.gd")


func _ground_material() -> ShaderMaterial:
	var material := ShaderMaterial.new()
	material.shader = load(Feature.TerrainMaterial.SHADER_PATH)
	return material


func test_the_block_sets_uniforms_on_ground_materials_only() -> void:
	var ground := _ground_material()
	var other := ShaderMaterial.new()
	var manifest := {"lighting": {"ground": {"tint": [1.0, 0.8, 0.5], "macro_strength": 0.4}}}
	var changed: int = Feature.add(manifest, {"g": ground, "o": other, "s": StandardMaterial3D.new()})
	check(changed == 1, "one material changed")
	check(ground.get_shader_parameter("tint").is_equal_approx(Color(1.0, 0.8, 0.5)), "tint is a colour")
	check(is_equal_approx(ground.get_shader_parameter("macro_strength"), 0.4), "number passes through")


func test_no_block_still_fades_the_ground_to_the_sky_horizon() -> void:
	var ground := _ground_material()
	var manifest := {"lighting": {"fog": {"color": [0.7, 0.6, 0.5]}, "post": {"sky_model": "gradient", "sky_horizon_color": [0.8, 0.7, 0.55]}}}
	check(Feature.add(manifest, {"g": ground}) == 1, "ground material changed")
	check(ground.get_shader_parameter("horizon_colour").is_equal_approx(Color(0.8, 0.7, 0.55, 1.0)), "sky horizon colour wins")
	check(is_equal_approx(ground.get_shader_parameter("horizon_strength"), Feature.HORIZON_STRENGTH_DEFAULT), "default strength")


func test_horizon_defaults_fall_back_to_fog_and_yield_to_the_block() -> void:
	var fog_only: Dictionary = Feature.with_horizon_defaults({"lighting": {"fog": {"color": [0.1, 0.2, 0.3]}}})
	check(fog_only["horizon_colour"] == [0.1, 0.2, 0.3], "fog colour used")
	var own: Dictionary = Feature.with_horizon_defaults({"lighting": {"ground": {"horizon_strength": 0.3}, "post": {"sky_model": "gradient"}}})
	check(is_equal_approx(own["horizon_strength"], 0.3) and not own.has("horizon_colour"), "block wins, no colour without sky or fog")


func test_the_scattering_sky_turns_the_painted_horizon_off() -> void:
	var ground: Dictionary = Feature.with_horizon_defaults({"lighting": {"ground": {"horizon_strength": 0.8}}})
	check(is_equal_approx(ground["horizon_strength"], 0.0), "aerial perspective does the haze")


func test_add_turf_grains_grass_on_the_ground_shader_only() -> void:
	var grass := _ground_material()
	var sand := _ground_material()
	var card := ShaderMaterial.new()
	var manifest := {"materials": [{"id": "g", "class": "grass"}, {"id": "s", "class": "terrain"}, {"id": "c", "class": "grass"}]}
	check(Feature.add_turf(manifest, {"g": grass, "s": sand, "c": card}) == 1, "one material turned to turf")
	check(is_equal_approx(grass.get_shader_parameter(Feature.UNIFORM_GRAIN), Feature.TURF_STRENGTH), "grass grained")
	check(sand.get_shader_parameter(Feature.UNIFORM_GRAIN) == null, "other ground left alone")


func test_add_counts_turf_with_the_ground_overrides() -> void:
	var grass := _ground_material()
	var manifest := {"materials": [{"id": "g", "class": "grass"}], "lighting": {"ground": {"macro_strength": 0.4}}}
	check(Feature.add(manifest, {"g": grass}) == 2, "ground override and turf both counted")


func test_far_detail_keys_reach_the_ground_shader() -> void:
	# The relief, rock breakup, repeat breaker and scrub keys are shader uniforms, so a biome
	# pack's values arrive; a key the shader lacks would read back as null.
	var ground := _ground_material()
	var detail := {"untile": 1.0, "relief_strength": 0.6, "relief_cell_m": 0.5, "relief_gully": 0.8,
			"relief_shade": 0.35, "strata_relief": 1.0, "rock_slope_start": 0.16, "rock_slope_end": 0.62,
			"rock_breakup": 0.3, "rock_breakup_m": 30.0, "speckle_density": 0.4, "speckle_cell_m": 1.6,
			"speckle_start_m": 40.0, "speckle_full_m": 90.0}
	var manifest := {"lighting": {"ground": detail.merged({"speckle_colour": [0.27, 0.24, 0.14]})}}
	check(Feature.add(manifest, {"g": ground}) == 1, "ground material changed")
	for key: String in detail:
		check(is_equal_approx(ground.get_shader_parameter(key), detail[key]), "%s reaches the shader" % key)
	check(ground.get_shader_parameter("speckle_colour").is_equal_approx(Color(0.27, 0.24, 0.14)), "scrub colour is a colour")

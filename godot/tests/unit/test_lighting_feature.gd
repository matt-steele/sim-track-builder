## Unit tests for addons/stbg_runtime/features/lighting_feature.gd.
extends "res://tests/unit_test.gd"

const Feature := preload("res://addons/stbg_runtime/features/lighting_feature.gd")
const Builder := preload("res://tests/runtime/stbg_fixture_builder.gd")

const SCRATCH := "user://stbg_lighting_test"


## The example manifest with its lighting block changed by `changes`.
func _manifest(changes: Dictionary) -> Dictionary:
	var path := Builder.docs_root().path_join("0.3.0").path_join(Builder.EXAMPLE_FILE)
	var manifest: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(path))
	manifest["lighting"].merge(changes, true)
	return manifest


## Adds the rig for `changes` under a fresh root; returns `{"root", "rig", "errors"}`.
func _rig(changes: Dictionary) -> Dictionary:
	var root := Node3D.new()
	var errors: Array[String] = []
	var rig := Feature.add(_manifest(changes), SCRATCH, root, errors)
	return {"root": root, "rig": rig, "errors": errors}


func test_add_builds_sun_and_environment_from_the_manifest() -> void:
	var built := _rig({"exposure_ev": 1.0, "fog": {"density": 0.01, "color": [0.5, 0.6, 0.7]}, "post": {"sky_model": "gradient"}})
	var environment: Environment = built["rig"].get_node("Environment").environment
	check(built["errors"].is_empty(), "no errors")
	check(built["root"].has_node("Lighting/Sun"), "sun")
	check_near(environment.tonemap_exposure, 2.0, "one stop doubles exposure")
	check(environment.fog_enabled, "fog on")
	check_near(environment.fog_density, 0.01, "fog density")
	check(environment.sky.sky_material is ProceduralSkyMaterial, "procedural sky")
	check(environment.sdfgi_enabled == Feature.EngineAdapter.supports_sdfgi(), "example uses sdfgi where supported")
	built["root"].free()


func test_no_fog_when_density_is_zero_and_gi_none_disables_sdfgi() -> void:
	var built := _rig({"gi_mode": "none", "post": {"sky_model": "gradient"}})
	var environment: Environment = built["rig"].get_node("Environment").environment
	check(not environment.fog_enabled, "fog off")
	check(not environment.sdfgi_enabled, "no sdfgi")
	check(not built["rig"].has_node("VoxelGI"), "no voxel gi")
	built["root"].free()


func test_voxelgi_mode_adds_a_box_over_the_chunks() -> void:
	var built := _rig({"gi_mode": "voxelgi"})
	var gi: VoxelGI = built["rig"].get_node("VoxelGI")
	check(gi.size.x > 0.0 and gi.size.y > 0.0 and gi.size.z > 0.0, "box %s" % [gi.size])
	built["root"].free()


func test_missing_hdri_is_reported_and_the_procedural_sky_is_used() -> void:
	var built := _rig({"sky": {"kind": "hdri", "hdri": "sky/none.exr"}, "post": {"sky_model": "gradient"}})
	var environment: Environment = built["rig"].get_node("Environment").environment
	check(built["errors"].size() == 1, "one error %s" % [built["errors"]])
	check(environment.sky.sky_material is ProceduralSkyMaterial, "fallback sky")
	built["root"].free()


func test_an_hdri_path_leaving_the_package_is_refused() -> void:
	var built := _rig({"sky": {"kind": "hdri", "hdri": "../outside.exr"}, "post": {"sky_model": "gradient"}})
	var environment: Environment = built["rig"].get_node("Environment").environment
	check(built["errors"].size() == 1 and ".." in built["errors"][0], "one path error %s" % [built["errors"]])
	check(environment.sky.sky_material is ProceduralSkyMaterial, "procedural fallback")
	built["root"].free()


func test_set_time_of_day_points_the_sun_and_fades_it_at_night() -> void:
	var built := _rig({"start_time_h": 12.0, "post": {"sky_model": "gradient"}})
	var sun: DirectionalLight3D = built["rig"].get_node("Sun")
	# Noon: the light travels downwards (the rig is unrotated, so the local basis is the world's).
	check(sun.visible and is_equal_approx(sun.light_energy, Feature.SUN_ENERGY), "full light at noon")
	check((-sun.basis.z).y < 0.0, "light points downwards")
	Feature.set_time_of_day(built["rig"], 0.0)
	check(not sun.visible and is_zero_approx(sun.light_energy), "dark at midnight")
	built["root"].free()


func test_an_overhead_sun_does_not_break_the_basis() -> void:
	var root := Node3D.new()
	var errors: Array[String] = []
	var manifest := _manifest({"latitude_deg": 0.0, "start_time_h": 12.0})
	var rig := Feature.add(manifest, SCRATCH, root, errors)
	var sun: DirectionalLight3D = rig.get_node("Sun")
	check(sun.basis.is_finite() and (-sun.basis.z).is_equal_approx(Vector3.DOWN), "straight down")
	root.free()


func test_a_post_block_sets_the_tone_mapper_and_sun_energy() -> void:
	var built := _rig({"post": {"sky_model": "gradient", "tonemap": "agx", "sun_energy": 2.0, "glow_intensity": 0.5}})
	var environment: Environment = built["rig"].get_node("Environment").environment
	check(environment.tonemap_mode == Environment.TONE_MAPPER_AGX and environment.glow_enabled, "post applied")
	Feature.set_time_of_day(built["rig"], 12.0)
	check(is_equal_approx(built["rig"].get_node("Sun").light_energy, 2.0), "sun energy from the block")
	built["root"].free()


func test_the_default_sky_scatters_and_the_air_colours_the_sun() -> void:
	var built := _rig({"start_time_h": 12.0, "post": {}})
	var environment: Environment = built["rig"].get_node("Environment").environment
	var sun: DirectionalLight3D = built["rig"].get_node("Sun")
	check(environment.sky.sky_material is ShaderMaterial, "scattering sky")
	check(sun.directional_shadow_mode == DirectionalLight3D.SHADOW_PARALLEL_4_SPLITS, "far shadows")
	var noon := sun.light_energy
	Feature.set_time_of_day(built["rig"], 17.5)
	check(sun.light_energy < noon and sun.light_color.b < sun.light_color.r, "evening sun dimmer and warmer")
	Feature.set_time_of_day(built["rig"], 0.0)
	check(not sun.visible, "no sun at midnight")
	built["root"].free()


func test_hour_of_reads_the_last_hour_set_and_defaults_to_midday() -> void:
	var rig := Node3D.new()
	check_near(Feature.hour_of(rig), Feature.DEFAULT_HOUR, "never set")
	rig.set_meta(Feature.META_HOUR, 6.5)
	check_near(Feature.hour_of(rig), 6.5, "after a set")
	rig.free()

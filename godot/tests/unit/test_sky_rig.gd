## Unit tests for ui/preview3d/sky_rig.gd.
extends "res://tests/unit_test.gd"

const SkyRig := preload("res://ui/preview3d/sky_rig.gd")
const Helpers := preload("res://tests/helpers.gd")


## The light rig of a new track's default sky.
func _rig() -> Dictionary:
	return JSON.parse_string(Helpers.stadium().sky_json())["rig"]


## A sky material, environment and sun to apply a rig to.
func _scene() -> Array:
	var env := Environment.new()
	env.sky = Sky.new()
	env.sky.sky_material = ShaderMaterial.new()
	return [env, DirectionalLight3D.new()]


func test_colour_and_direction_read_the_rigs_lists() -> void:
	check(SkyRig.colour([0.1, 0.2, 0.3]) == Color(0.1, 0.2, 0.3), "colour")
	var v := SkyRig.to_sun({"to_sun": [0.0, 2.0, 0.0]})
	check(v.is_equal_approx(Vector3.UP), "normalised direction")


func test_aim_points_the_light_from_the_sun_toward_the_ground() -> void:
	var sun := DirectionalLight3D.new()
	var toward := Vector3(1.0, 1.0, 0.0).normalized()
	SkyRig.aim(sun, toward)
	var shines: Vector3 = -sun.transform.basis.z
	check(shines.is_equal_approx(-toward), "shines away from the sun")
	SkyRig.aim(sun, Vector3.UP)
	check((-sun.transform.basis.z).is_equal_approx(Vector3.DOWN), "straight down")
	sun.free()


func test_apply_lights_the_sun_sky_and_environment() -> void:
	var scene := _scene()
	var env: Environment = scene[0]
	var sun: DirectionalLight3D = scene[1]
	var rig := _rig()
	SkyRig.new().apply(rig, env, sun)
	check_near(sun.light_energy, rig["sun_energy"], "sun strength")
	check(sun.shadow_enabled and sun.visible, "shadows on while the sun is up")
	check(env.ambient_light_source == Environment.AMBIENT_SOURCE_SKY, "ambient from the sky")
	check(env.tonemap_mode == Environment.TONE_MAPPER_FILMIC, "filmic tone mapping")
	check(env.fog_enabled and env.fog_density > 0.0, "haze")
	var material: ShaderMaterial = env.sky.sky_material
	check(material.get_shader_parameter("zenith_colour") == SkyRig.colour(rig["zenith"]), "sky colour")
	check_near(material.get_shader_parameter("cloud_cover"), rig["cloud_cover"], "cloud cover")
	sun.free()


func test_overcast_takes_the_sun_away_and_sets_the_global() -> void:
	var session := Helpers.stadium()
	var grey: Dictionary = JSON.parse_string(session.sky_with_weather_json("overcast"))
	# JSON numbers read back as floats, but the date is whole numbers.
	for key: String in ["year", "month", "day"]:
		grey["date"][key] = int(grey["date"][key])
	check(session.set_sky_json(JSON.stringify(grey)) == "", "the core takes overcast")
	var rig: Dictionary = JSON.parse_string(session.sky_json())["rig"]
	var scene := _scene()
	var sun: DirectionalLight3D = scene[1]
	SkyRig.new().apply(rig, scene[0], sun)
	check(sun.light_energy < _rig()["sun_energy"] * 0.2, "far less direct sun")
	check((scene[0] as Environment).adjustment_saturation < 1.0, "less saturated")
	sun.free()
	RenderingServer.global_shader_parameter_set(SkyRig.OVERCAST_GLOBAL, 0.0)


## The default rig with the clear photographic sky chosen on the track.
func _photo_rig() -> Dictionary:
	var session := Helpers.stadium()
	var settings: Dictionary = JSON.parse_string(session.sky_json())["settings"]
	settings["hdri"] = "clearNoon"
	# JSON numbers parse as floats, and the core wants whole numbers for the date.
	for part: String in ["year", "month", "day"]:
		settings["date"][part] = int(settings["date"][part])
	check(session.set_sky_json(JSON.stringify(settings)) == "", "the core takes the photo sky")
	return JSON.parse_string(session.sky_json())["rig"]


func test_load_panorama_reads_a_bundled_sky_and_refuses_a_missing_file() -> void:
	var texture := SkyRig.load_panorama("res://assets/skies/overcast.hdr")
	check(texture != null and texture.get_width() == 2 * texture.get_height(), "an equirectangular picture")
	check(SkyRig.load_panorama("res://assets/skies/none.hdr") == null, "a missing file gives null")


func test_a_photo_sky_swaps_in_the_panorama_shader_and_turns_it() -> void:
	var scene := _scene()
	var rig := _photo_rig()
	var applier := SkyRig.new()
	applier.apply(rig, scene[0], scene[1])
	var material: ShaderMaterial = scene[0].sky.sky_material
	check(material.shader == SkyRig.PHOTO_SHADER, "photo shader")
	check(material.get_shader_parameter("panorama") != null, "panorama bound")
	check_near(material.get_shader_parameter("yaw_deg"), rig["hdri"]["yaw_deg"], "turn from the core")
	var first: Texture2D = material.get_shader_parameter("panorama")
	applier.apply(rig, scene[0], scene[1])
	check(material.get_shader_parameter("panorama") == first, "the file is decoded once")
	scene[1].free()


func test_the_drawn_sky_comes_back_when_the_photo_is_cleared() -> void:
	var scene := _scene()
	var applier := SkyRig.new()
	applier.apply(_photo_rig(), scene[0], scene[1])
	applier.apply(_rig(), scene[0], scene[1])
	check(scene[0].sky.sky_material.shader == SkyRig.PROCEDURAL_SHADER, "procedural shader")
	scene[1].free()


func test_an_unreadable_photo_keeps_the_drawn_sky() -> void:
	var scene := _scene()
	var rig := _photo_rig()
	rig["hdri"]["file"] = "res://assets/skies/none.hdr"
	SkyRig.new().apply(rig, scene[0], scene[1])
	check(scene[0].sky.sky_material.shader == SkyRig.PROCEDURAL_SHADER, "fallback")
	scene[1].free()

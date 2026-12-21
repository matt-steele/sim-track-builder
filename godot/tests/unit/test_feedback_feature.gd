## Tests for addons/stbg_runtime/features/feedback_feature.gd: values fed into the real
## `StbgFeedback` bridge change what the road and foliage materials show (STBG-26).
extends "res://tests/unit_test.gd"

const Feature := preload("res://addons/stbg_runtime/features/feedback_feature.gd")
const Detail := preload("res://addons/stbg_runtime/adapter/detail.gdshader")

## A 4 x 3 road grid on a 400 m closed lap, 100 m between columns, 6 m between rows.
const GRID := {"columns": 4, "rows": 3, "along_spacing_m": 100.0, "across_min_m": -6.0, "across_spacing_m": 6.0}


## The bridge's static `create` (the class has no instances of its own to call it on).
func _create(grid: Dictionary, wind: Dictionary) -> Object:
	return ClassDB.class_call_static("StbgFeedback", "create", grid, true, 400.0, wind)


## A fresh bridge session with a steady 4 m/s wind along +x.
func _session() -> Object:
	check(ClassDB.class_exists("StbgFeedback"), "bridge class exists")
	return _create(GRID, {"mean_speed_ms": 4.0, "gust_fraction": 0.0})


func _road() -> ShaderMaterial:
	var road := ShaderMaterial.new()
	road.shader = Detail
	return road


## The largest byte of the pixels the feature last sent to the renderer for `channel`.
func _peak(feature: RefCounted, channel: String) -> int:
	return Array(feature.image_for(channel).get_data()).max()


func test_the_bridge_refuses_a_grid_with_a_missing_key() -> void:
	var made: Object = _create({"columns": 4}, {})
	check(made == null, "no session")


func test_contacts_change_the_road_texture_the_shader_reads() -> void:
	var session := _session()
	var road := _road()
	var feature := Feature.new(session)
	feature.bind_road(road)
	var rubber: ImageTexture = road.get_shader_parameter("rubber_map")
	check(rubber != null and _peak(feature, "rubber") == 0, "clean road before driving")
	check_near(road.get_shader_parameter("rubber_strength"), 1.0, "layer switched on")
	# Feed a slide on asphalt in, and the same texture the road draws with changes.
	check(session.contact(100.0, 0.0, 2.0, "asphalt"), "contact accepted")
	feature.refresh()
	check(road.get_shader_parameter("rubber_map") == rubber, "same texture resource")
	check(_peak(feature, "rubber") > 0, "rubber now in the texture")
	check(_peak(feature, "wear") > 0, "wear too")


func test_a_slide_on_gravel_or_an_unknown_surface_marks_nothing() -> void:
	var session := _session()
	var feature := Feature.new(session)
	var road := _road()
	feature.bind_road(road)
	check(session.contact(100.0, 0.0, 1.0, "gravel"), "gravel is a known class")
	check(not session.contact(100.0, 0.0, 1.0, "lava"), "lava is not")
	feature.refresh()
	check(_peak(feature, "rubber") == 0, "road still clean")


func test_the_wind_sways_the_blades_and_the_gusts_move_with_time() -> void:
	var session := _session()
	var grass := ShaderMaterial.new()
	var foliage := ShaderMaterial.new()
	var feature := Feature.new(session)
	feature.bind_wind(grass, foliage, Vector3.ZERO)
	var calm: float = grass.get_shader_parameter("wind_m")
	check(calm > 0.0 and foliage.get_shader_parameter("wind_strength_m") > 0.0, "steady wind sways")
	# A stronger wind in a second session sways more.
	var gale: Object = _create(GRID, {"mean_speed_ms": 12.0, "gust_fraction": 0.0})
	Feature.new(gale).bind_wind(grass, foliage, Vector3.ZERO)
	check(grass.get_shader_parameter("wind_m") > calm, "gale sways more")


func test_refresh_with_nothing_bound_does_nothing() -> void:
	var feature := Feature.new(_session())
	feature.refresh()
	check(feature.texture_for("rubber") == null and feature.image_for("rubber") == null, "nothing before bind_road")


func test_the_road_shader_declares_the_uniforms_the_feature_sets() -> void:
	var road := _road()
	Feature.new(_session()).bind_road(road)
	for uniform: String in ["rubber_map", "wear_map", "rubber_strength", "wear_strength"]:
		check(road.shader.code.contains("uniform") and road.shader.code.contains(uniform), "shader declares %s" % uniform)


func test_the_bridge_reports_dust_by_class_and_slide() -> void:
	var session := _session()
	# Sand kicks up its full dust on a long slide, asphalt little, and an unknown class none.
	check_near(session.dust("sand", 10.0), 1.0, "sand, long slide")
	check_near(session.dust("sand", 1.0), 0.5, "sand, short slide")
	check(session.dust("asphalt", 10.0) < 0.5 and session.dust("asphalt", 10.0) > 0.0, "asphalt raises little")
	check_near(session.dust("lava", 10.0), 0.0, "unknown class")
	check_near(session.dust("sand", 0.0), 0.0, "no slide")


## A stand-in source: a 2 x 1 layer of fixed texels per channel, no wind.
class FakeSource:
	extends RefCounted

	func rubber_id() -> int:
		return 0

	func wear_id() -> int:
		return 1

	func layer_texels(_id: int) -> Dictionary:
		return {"columns": 2, "rows": 1, "r8": PackedByteArray([10, 200])}

	func wind(_position: Vector3, _height: float) -> Vector3:
		return Vector3.ZERO


func test_bind_roads_shows_one_texture_on_every_road_material() -> void:
	var first := _road()
	var second := _road()
	var feature := Feature.new(FakeSource.new())
	feature.bind_roads([first, second] as Array[ShaderMaterial])
	var rubber: ImageTexture = first.get_shader_parameter("rubber_map")
	check(rubber != null and second.get_shader_parameter("rubber_map") == rubber, "shared rubber texture")
	check_near(second.get_shader_parameter("wear_strength"), 1.0, "wear on the second road")
	check(_peak(feature, "rubber") == 200, "texels uploaded")

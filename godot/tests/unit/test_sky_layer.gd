## Unit tests for ui/preview3d/sky_layer.gd.
extends "res://tests/unit_test.gd"

const SkyLayer := preload("res://ui/preview3d/sky_layer.gd")
const Helpers := preload("res://tests/helpers.gd")


## A sky layer attached to a fresh environment and sun, showing the stadium.
func _layer(session: TrackSession) -> RefCounted:
	var env := Environment.new()
	env.sky = Sky.new()
	env.sky.sky_material = ShaderMaterial.new()
	var sun: DirectionalLight3D = add(DirectionalLight3D.new())
	var layer := SkyLayer.new()
	layer.attach(env, sun)
	layer.panel = add(layer.panel)
	layer.show_session(session)
	return layer


func test_show_session_lights_the_scene_and_fills_the_card() -> void:
	var layer := _layer(Helpers.stadium())
	check(layer._sun.light_energy > 0.0, "the sun is lit")
	check(layer.panel.weather_box.selected == 0, "the card shows clear weather")


func test_a_card_edit_changes_the_track_and_is_reported_once() -> void:
	var session := Helpers.stadium()
	var layer := _layer(session)
	var seen := [0]
	layer.edited.connect(func() -> void: seen[0] += 1)
	layer.panel.time_slider.value = 20.5
	check(seen[0] == 1, "reported")
	var settings: Dictionary = JSON.parse_string(session.sky_json())["settings"]
	check_near(settings["timeH"], 20.5, "the track has the new time")
	check(session.undo(), "the edit can be undone")


func test_a_refused_edit_shows_why_and_changes_nothing() -> void:
	var session := Helpers.stadium()
	var layer := _layer(session)
	layer.panel.month_box.value = 2
	layer.panel.day_box.value = 30
	check(layer.panel.error_label.text != "", "the card says why")
	var date: Dictionary = JSON.parse_string(session.sky_json())["settings"]["date"]
	check(int(date["day"]) != 30, "the track keeps its date")


func test_choosing_overcast_takes_the_sun_down() -> void:
	var layer := _layer(Helpers.stadium())
	var clear: float = layer._sun.light_energy
	layer.panel.weather_box.select(2)
	layer.panel.weather_box.item_selected.emit(2)
	check(layer._sun.light_energy < clear * 0.2, "far less direct sun")
	check(layer.panel.weather_box.selected == 2, "the card shows overcast")
	RenderingServer.global_shader_parameter_set(&"sky_overcast", 0.0)


func test_with_no_track_nothing_happens() -> void:
	var layer := SkyLayer.new()
	layer.refresh()
	layer._on_changed({})
	layer._on_preset("overcast")
	check(true, "no crash")
	# The card was never added to the tree, so nothing else would free it.
	layer.panel.free()
